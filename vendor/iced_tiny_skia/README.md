# iced_tiny_skia 0.13.0 (corrigido para o RustSimu)

Cópia de `iced_tiny_skia` 0.13.0 (licença MIT, https://github.com/iced-rs/iced),
o renderizador por software que o Iced usa quando não encontra GPU.
Entra pelo `[patch.crates-io]` do `Cargo.toml` da raiz.

Defeitos corrigidos (procurar `RustSimu:` no código):

1. `lib.rs` e `layer.rs`: o recorte de uma tela (`canvas`) estava em
   coordenadas da própria tela, sem a translação para o sítio dela na janela.
   A folha aparecia cortada num retângulo encostado ao canto da janela, e o
   texto da tela saía por cima dos painéis vizinhos.
2. `engine.rs` e `primitive.rs`: a caixa de um traço não contava com a
   espessura. Uma linha horizontal ou vertical tinha área zero e era
   descartada: fios, molduras e grelha não apareciam.
3. `layer.rs`: o texto de uma tela tem limites infinitos. Quando mudava (por
   exemplo, ao selecionar o motor), a zona a redesenhar ficava infinita e a
   ordenação em `damage::group` fazia o programa cair. As zonas ficam
   recortadas à camada.

Ao atualizar o Iced, confirmar se a versão nova já traz as correções e
retirar esta cópia.
