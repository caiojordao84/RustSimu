package io.github.caiojordao84.rustsimu;

import android.app.Activity;
import android.app.NativeActivity;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.os.ParcelFileDescriptor;
import android.print.PageRange;
import android.print.PrintAttributes;
import android.print.PrintDocumentAdapter;
import android.print.PrintDocumentInfo;
import android.print.PrintManager;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

/** Só existe para abrir, exportar e imprimir ficheiros; o resto da aplicação é em Rust. */
public final class RustSimuActivity extends NativeActivity {
    private static final int PICK_PROJECT = 1;
    private static final int EXPORT_FILE = 2;
    private static final String EXPORT_PATH = "exportar";
    private static final long MAX_BYTES = 64L * 1024 * 1024;

    /**
     * Onde os seletores abrem: a raiz "Downloads". Sem isto o Android volta ao último sítio
     * usado; se for "aparelho › Download › …" (pelo armazenamento interno), ao abrir ficheiros
     * essa pasta aparece vazia, embora tenha ficheiros.
     */
    private static final Uri DOWNLOADS = DocumentsContract.buildRootUri(
            "com.android.providers.downloads.documents", "downloads");

    /** As imagens do aparelho, para o relatório de conversão. */
    private static final Uri IMAGES = DocumentsContract.buildRootUri(
            "com.android.providers.media.documents", "images_root");

    /** Ficheiro à espera de o utilizador escolher onde o pôr. */
    private String exportPath;

    static {
        System.loadLibrary("rustsimu_mobile");
    }

    /** Um dos dois vem vazio. Implementado em `picker.rs`. */
    private static native void received(String path, String error);

    /** Resultado de `exportFile`; `error` vazio se correu bem. */
    private static native void exported(String error);

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        if (state != null) {
            exportPath = state.getString(EXPORT_PATH);
        }
    }

    @Override
    protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putString(EXPORT_PATH, exportPath);
    }

    /** Chamado pelo Rust, noutra thread: copia o ficheiro para onde o utilizador escolher. */
    void exportFile(String path, String name) {
        runOnUiThread(() -> {
            exportPath = path;
            Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE)
                    // Um tipo conhecido faria o Android acrescentar outra extensão ao nome.
                    .setType("application/octet-stream")
                    .putExtra(Intent.EXTRA_TITLE, name)
                    .putExtra(DocumentsContract.EXTRA_INITIAL_URI, DOWNLOADS);
            try {
                startActivityForResult(intent, EXPORT_FILE);
            } catch (ActivityNotFoundException e) {
                exported("o aparelho não tem onde salvar arquivos");
            }
        });
    }

    /** Chamado pelo Rust, noutra thread: abre um endereço no navegador. */
    void openUrl(String url) {
        runOnUiThread(() -> {
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
            } catch (ActivityNotFoundException e) {
                exported("o aparelho não tem navegador");
            }
        });
    }

    /**
     * Chamado pelo Rust, noutra thread: entrega o PDF em `path` ao serviço de impressão do
     * Android, que escolhe a impressora (ou grava em PDF).
     */
    void printFile(String path, String name) {
        runOnUiThread(() -> {
            PrintManager printing = (PrintManager) getSystemService(Context.PRINT_SERVICE);
            if (printing == null) {
                exported("o aparelho não tem serviço de impressão");
                return;
            }
            printing.print(name, new PdfAdapter(path, name), null);
        });
    }

    /** Um PDF já feito: o Android não precisa de o paginar. */
    private static final class PdfAdapter extends PrintDocumentAdapter {
        private final String path;
        private final String name;

        PdfAdapter(String path, String name) {
            this.path = path;
            this.name = name;
        }

        @Override
        public void onLayout(PrintAttributes old, PrintAttributes now, CancellationSignal cancel,
                LayoutResultCallback callback, Bundle extras) {
            if (cancel.isCanceled()) {
                callback.onLayoutCancelled();
                return;
            }
            PrintDocumentInfo info = new PrintDocumentInfo.Builder(name)
                    .setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT)
                    .build();
            callback.onLayoutFinished(info, !now.equals(old));
        }

        @Override
        public void onWrite(PageRange[] pages, ParcelFileDescriptor destination,
                CancellationSignal cancel, WriteResultCallback callback) {
            try (InputStream in = new FileInputStream(path);
                    OutputStream out = new FileOutputStream(destination.getFileDescriptor())) {
                byte[] buffer = new byte[64 * 1024];
                for (int n; (n = in.read(buffer)) > 0; ) {
                    if (cancel.isCanceled()) {
                        callback.onWriteCancelled();
                        return;
                    }
                    out.write(buffer, 0, n);
                }
            } catch (IOException e) {
                callback.onWriteFailed(e.getMessage());
                return;
            }
            callback.onWriteFinished(new PageRange[] {PageRange.ALL_PAGES});
        }
    }

    private void export(String path, Uri uri) {
        try (InputStream in = new FileInputStream(path);
                OutputStream out = getContentResolver().openOutputStream(uri, "wt")) {
            if (out == null) {
                throw new IOException("o destino não está disponível");
            }
            byte[] buffer = new byte[64 * 1024];
            for (int n; (n = in.read(buffer)) > 0; ) {
                out.write(buffer, 0, n);
            }
        } catch (IOException | RuntimeException e) {
            exported(String.valueOf(e.getMessage()));
            return;
        }
        exported("");
    }

    /** Chamado pelo Rust, noutra thread. */
    void pickProject() {
        // Os projetos não têm um tipo MIME próprio, por isso mostra todos os ficheiros.
        pick("*/*", DOWNLOADS);
    }

    /** Chamado pelo Rust, noutra thread: uma imagem para o relatório de conversão. */
    void pickImage() {
        pick("image/*", IMAGES);
    }

    /** O ficheiro escolhido chega por `received`, como um projeto. */
    private void pick(String type, Uri start) {
        runOnUiThread(() -> {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE)
                    .setType(type)
                    .putExtra(DocumentsContract.EXTRA_INITIAL_URI, start);
            try {
                startActivityForResult(intent, PICK_PROJECT);
            } catch (ActivityNotFoundException e) {
                received("", "o aparelho não tem seletor de arquivos");
            }
        });
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (result != Activity.RESULT_OK || data == null || data.getData() == null) {
            return;
        }
        Uri uri = data.getData();
        if (request == EXPORT_FILE && exportPath != null) {
            String path = exportPath;
            exportPath = null;
            new Thread(() -> export(path, uri)).start();
            return;
        }
        if (request != PICK_PROJECT) {
            return;
        }
        // O ficheiro pode vir da nuvem: não bloquear a interface.
        new Thread(() -> {
            try {
                received(copy(uri).getPath(), "");
            } catch (IOException | RuntimeException e) {
                received("", String.valueOf(e.getMessage()));
            }
        }).start();
    }

    private File copy(Uri uri) throws IOException {
        File dir = new File(getCacheDir(), "recebido");
        if (!dir.isDirectory() && !dir.mkdirs()) {
            throw new IOException("sem espaço para copiar o arquivo");
        }
        File file = new File(dir, displayName(uri));
        try (InputStream in = getContentResolver().openInputStream(uri);
                OutputStream out = new FileOutputStream(file)) {
            if (in == null) {
                throw new IOException("o arquivo não está disponível");
            }
            byte[] buffer = new byte[64 * 1024];
            long total = 0;
            for (int n; (n = in.read(buffer)) > 0; ) {
                total += n;
                if (total > MAX_BYTES) {
                    throw new IOException("o arquivo é grande demais para um projeto");
                }
                out.write(buffer, 0, n);
            }
        } catch (IOException | RuntimeException e) {
            file.delete();
            throw e;
        }
        return file;
    }

    private String displayName(Uri uri) {
        String name = null;
        try (Cursor c = getContentResolver().query(
                uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                name = c.getString(0);
            }
        }
        // O nome vem de outra aplicação: só interessa a última parte, sem pastas.
        name = name == null ? "" : new File(name).getName();
        return name.isEmpty() || name.equals(".") || name.equals("..") ? "projeto.json" : name;
    }
}
