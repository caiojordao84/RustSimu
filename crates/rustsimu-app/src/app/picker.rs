//! Seletor de ficheiros do Android. A `RustSimuActivity` (Java) mostra-o, copia o
//! ficheiro escolhido para a área privada e devolve aqui o caminho da cópia.

use std::sync::Mutex;

use jni::objects::{JClass, JObject, JString, JValue};
use jni::{JNIEnv, JavaVM};
use slint::android::AndroidApp;

use crate::AppWindow;

struct Link {
    window: Option<slint::Weak<AppWindow>>,
    /// Ficheiro recebido antes de haver janela: o Android pode ter fechado a aplicação
    /// enquanto o seletor estava aberto.
    waiting: Option<(String, String)>,
}

static LINK: Mutex<Link> = Mutex::new(Link {
    window: None,
    waiting: None,
});

/// Chama um método da atividade, com textos por argumentos.
fn call(app: &AndroidApp, method: &str, args: &[&str]) -> jni::errors::Result<()> {
    // SAFETY: o `android-activity` garante os dois ponteiros enquanto a `app` existe, e
    // a referência global da atividade não é libertada aqui.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast())? };
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let texts = args
        .iter()
        .map(|a| env.new_string(a))
        .collect::<Result<Vec<_>, _>>()?;
    let values: Vec<JValue> = texts.iter().map(|t| JValue::Object(t)).collect();
    let signature = format!("({})V", "Ljava/lang/String;".repeat(args.len()));
    let result = env.call_method(&activity, method, signature, &values);
    if result.is_err() {
        let _ = env.exception_clear();
    }
    result.map(|_| ())
}

/// Pede ao Android que mostre o seletor.
pub fn show(app: &AndroidApp) -> jni::errors::Result<()> {
    call(app, "pickProject", &[])
}

/// O seletor, só com imagens (para o relatório de conversão).
pub fn show_images(app: &AndroidApp) -> jni::errors::Result<()> {
    call(app, "pickImage", &[])
}

/// Pede ao utilizador onde pôr uma cópia do ficheiro.
pub fn export(app: &AndroidApp, path: &str, name: &str) -> jni::errors::Result<()> {
    call(app, "exportFile", &[path, name])
}

/// Entrega um PDF ao serviço de impressão do Android.
pub fn print(app: &AndroidApp, path: &str, name: &str) -> jni::errors::Result<()> {
    call(app, "printFile", &[path, name])
}

/// Abre um endereço no navegador.
pub fn open_url(app: &AndroidApp, url: &str) -> jni::errors::Result<()> {
    call(app, "openUrl", &[url])
}

/// Liga a janela que recebe os ficheiros escolhidos.
pub fn attach(ui: &AppWindow) {
    use slint::ComponentHandle;
    let waiting = {
        let mut link = LINK.lock().unwrap();
        link.window = Some(ui.as_weak());
        link.waiting.take()
    };
    if let Some((path, error)) = waiting {
        ui.app().invoke_received(path.into(), error.into());
    }
}

/// `RustSimuActivity.received(String path, String error)`; um dos dois vem vazio.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_caiojordao84_rustsimu_RustSimuActivity_received(
    mut env: JNIEnv,
    _class: JClass,
    path: JString,
    error: JString,
) {
    let mut text = |s: &JString| env.get_string(s).map(String::from).unwrap_or_default();
    let (path, error) = (text(&path), text(&error));
    let mut link = LINK.lock().unwrap();
    match link.window.clone() {
        Some(window) => {
            // Só falha quando a aplicação já está a fechar.
            let _ = window.upgrade_in_event_loop(move |ui| {
                ui.app().invoke_received(path.into(), error.into());
            });
        }
        None => link.waiting = Some((path, error)),
    }
}

/// `RustSimuActivity.exported(String error)`; vazio se correu bem.
#[unsafe(no_mangle)]
extern "system" fn Java_io_github_caiojordao84_rustsimu_RustSimuActivity_exported(
    mut env: JNIEnv,
    _class: JClass,
    error: JString,
) {
    let error = env.get_string(&error).map(String::from).unwrap_or_default();
    if let Some(window) = LINK.lock().unwrap().window.clone() {
        // Só falha quando a aplicação já está a fechar.
        let _ = window.upgrade_in_event_loop(move |ui| ui.app().invoke_exported(error.into()));
    }
}
