// Descarrega o programa, repõe o que estava guardado e abre-o. As funções de `window.rustsimu` são as que
// `crates/rustsimu-app/src/app/web.rs` chama.

import { avisos, guarda, le } from "./guarda.js";

const TEXTOS = {
  pt: ["A abrir o RustSimu…", "Não abriu: "],
  es: ["Abriendo RustSimu…", "No se abrió: "],
  en: ["Opening RustSimu…", "It did not open: "],
};
const [ABRE, NAO_ABRIU] = TEXTOS[navigator.language.slice(0, 2)] ?? TEXTOS.en;

const barra = document.querySelector("#barra i"), texto = document.querySelector("#texto");
texto.textContent = ABRE;
const erros = window.erros = [];
const falha = (e) => { erros.push(String(e)); console.error(e); texto.textContent = NAO_ABRIU + e; };

const entrega = (nome, bytes, abre) => {
  const tipo = nome.endsWith(".pdf") ? "application/pdf" : "application/octet-stream";
  const url = URL.createObjectURL(new Blob([bytes.slice()], { type: tipo }));
  setTimeout(() => URL.revokeObjectURL(url), 60000);
  // O navegador pode não deixar abrir outro separador: descarrega-se.
  if (abre && window.open(url, "_blank")) return;
  Object.assign(document.createElement("a"), { href: url, download: nome }).click();
};

window.rustsimu = {
  escolhe: (extensoes, varios) => new Promise((pronto) => {
    const campo = Object.assign(document.createElement("input"), { type: "file", accept: extensoes, multiple: varios });
    campo.onchange = async () => pronto(await Promise.all([...campo.files].map(async (f) => [f.name, new Uint8Array(await f.arrayBuffer())])));
    campo.oncancel = () => pronto([]);
    campo.click();
  }),
  descarrega: (nome, bytes) => entrega(nome, bytes, false),
  mostra: (nome, bytes) => entrega(nome, bytes, true),
  visita: (endereco) => { window.open(endereco, "_blank", "noopener"); },
  guarda,
  erro: falha,
  // Com `?tempos=1` na barra de baixo; com `?tempos=2` também na consola, imagem a imagem.
  mede: () => Number(new URLSearchParams(location.search).get("tempos")),
  regista: (linha) => console.log(linha),
};

/** Descarrega mostrando quanto falta; as duas partes somam a barra. */
const partes = [0, 0];
const traz = async (endereco, i, peso) => {
  const r = await fetch(endereco);
  if (!r.ok) throw new Error(endereco + ": " + r.status);
  // Comprimido pelo caminho, o tamanho anunciado é menor do que o que chega: a barra para nos 100 %.
  const total = Number(r.headers.get("content-length")) || 0, pedacos = [];
  let feito = 0;
  for (const leitor = r.body.getReader(); ;) {
    const { done, value } = await leitor.read();
    if (done) break;
    pedacos.push(value);
    feito += value.length;
    if (total) partes[i] = peso * Math.min(1, feito / total);
    barra.style.width = 100 * (partes[0] + partes[1]) + "%";
  }
  return new Uint8Array(await new Blob(pedacos).arrayBuffer());
};

// No macOS, Option com uma letra escreve um sinal: os atalhos `Alt + N`, `Alt + W` e `Alt + T` só chegam ao
// programa se a tecla for a letra.
for (const tipo of ["keydown", "keyup"]) {
  window.addEventListener(tipo, (e) => {
    const letra = /^Key([NTW])$/.exec(e.code)?.[1].toLowerCase();
    if (!letra || !e.altKey || e.ctrlKey || e.metaKey || e.key.toLowerCase() === letra) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    e.target.dispatchEvent(new KeyboardEvent(tipo, { key: letra, code: e.code, altKey: true, bubbles: true, cancelable: true }));
  }, true);
}

try {
  const t0 = performance.now();
  const programa = await import("./rustsimu.js");
  let guarda_bem = true;
  const guardado = le().catch((e) => { console.error(e); guarda_bem = false; return []; });
  const [codigo, dados, ficheiros] = await Promise.all([traz("rustsimu_bg.wasm", 0, 0.8), traz("dados.gz", 1, 0.2), guardado]);
  const t1 = performance.now();
  await programa.default({ module_or_path: codigo });
  const t2 = performance.now();
  // O Slint entrega o comando ao navegador com uma exceção que não é um erro.
  try {
    programa.start(dados, ficheiros, matchMedia("(pointer: coarse)").matches);
  } catch (e) {
    if (!String(e).includes("exceptions for control flow")) throw e;
  }
  avisos.mudou = programa.changed_elsewhere;
  avisos.falhou = (e) => { console.error(e); guarda_bem = false; programa.not_kept(); };
  if (!guarda_bem) programa.not_kept();
  // Um separador escondido pode ser fechado sem mais avisos.
  document.addEventListener("visibilitychange", () => { if (document.hidden) programa.store_now(); });
  window.addEventListener("pagehide", () => programa.store_now());
  // Sem onde guardar, fechar perdia o trabalho; com ele, a cópia de recuperação está cá na visita seguinte.
  window.addEventListener("beforeunload", (e) => { if (!guarda_bem && programa.unsaved()) e.preventDefault(); });
  document.querySelector("#espera").remove();
  window.tempos = { descarregar: t1 - t0, preparar: t2 - t1, abrir: performance.now() - t2 };
} catch (e) { falha(e); }
