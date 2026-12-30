// O que fica guardado no navegador entre visitas: o disco em memória do programa, ficheiro a ficheiro, numa
// base de dados IndexedDB. Quem decide o que se guarda é `crates/rustsimu-app/src/app/web.rs`.

const LOJA = "ficheiros";
// As cópias de recuperação são de um separador: nenhum outro as vê enquanto ele estiver aberto.
const RECUPERACAO = "/estado/recuperacao/";

const eu = crypto.getRandomValues(new Uint32Array(2)).join("-");
const canal = new BroadcastChannel("rustsimu");
let base = null;
let porGuardar = new Map();
let pediu = false;

/** Chamada se não se conseguir guardar, e quando outro separador muda um ficheiro. */
export const avisos = { falhou: () => {}, mudou: () => {} };

const fim = (pedido) => new Promise((sim, nao) => {
  pedido.onsuccess = () => sim(pedido.result);
  pedido.onerror = () => nao(pedido.error);
});

/** Os separadores abertos. Cada um segura uma reserva com o seu nome, que cai quando ele fecha, mesmo que rebente. */
const abertos = async () => {
  // Só há reservas em https e em localhost.
  if (!navigator.locks) return new Set([eu]);
  await new Promise((pronto) => {
    navigator.locks.request("rustsimu-" + eu, () => { pronto(); return new Promise(() => {}); });
  });
  const { held } = await navigator.locks.query();
  return new Set(held.map((r) => r.name.replace("rustsimu-", "")));
};

/** O que ficou das visitas anteriores: `[[caminho, bytes, quando], …]`. */
export const le = async () => {
  const pedido = indexedDB.open("rustsimu", 1);
  pedido.onupgradeneeded = () => pedido.result.createObjectStore(LOJA, { keyPath: "caminho" });
  base = await fim(pedido);
  const vivos = await abertos();
  const loja = base.transaction(LOJA, "readwrite").objectStore(LOJA);
  const ficheiros = [];
  for (const f of await fim(loja.getAll())) {
    if (f.caminho.startsWith(RECUPERACAO)) {
      if (vivos.has(f.separador)) continue;
      // A partir daqui a cópia é deste separador: outro que se abra não a oferece também.
      loja.put({ ...f, separador: eu });
    }
    ficheiros.push([f.caminho, f.bytes, f.quando]);
  }
  return ficheiros;
};

const escreve = () => {
  const mudancas = [...porGuardar.values()];
  porGuardar = new Map();
  if (!base) return;
  const acao = base.transaction(LOJA, "readwrite");
  const loja = acao.objectStore(LOJA);
  for (const f of mudancas) f.bytes ? loja.put(f) : loja.delete(f.caminho);
  acao.oncomplete = () => {
    for (const f of mudancas) if (!f.caminho.startsWith(RECUPERACAO)) canal.postMessage(f);
  };
  acao.onabort = () => avisos.falhou(acao.error);
};

/** Guarda um ficheiro, ou apaga-o se não vierem bytes. As mudanças da mesma vez vão juntas. */
export const guarda = (caminho, bytes, quando) => {
  if (porGuardar.size === 0) queueMicrotask(escreve);
  // Os bytes estão na memória do programa, que muda a seguir: é preciso uma cópia.
  porGuardar.set(caminho, { caminho, bytes: bytes?.slice(), quando, separador: eu });
  // Com o primeiro projeto, pede-se ao navegador que não o apague para arranjar espaço.
  if (!pediu && bytes && caminho.startsWith("/projetos/")) {
    pediu = true;
    navigator.storage?.persist?.();
  }
};

canal.onmessage = ({ data: f }) => avisos.mudou(f.caminho, f.bytes, f.quando);
