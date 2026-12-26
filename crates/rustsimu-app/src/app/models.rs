//! Atualizar as listas que o Slint mostra sem as recriar.

use slint::{Model, VecModel};

/// Copia `rows` para o modelo, mexendo só nas linhas que mudaram. Assim os elementos
/// do Slint não são recriados a cada passo, e um botão mantido premido continua a
/// receber o "soltar" do dedo.
pub(crate) fn sync_model<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    if model.row_count() != rows.len() {
        model.set_vec(rows);
        return;
    }
    for (i, row) in rows.into_iter().enumerate() {
        if model.row_data(i).as_ref() != Some(&row) {
            model.set_row_data(i, row);
        }
    }
}
