import { PLATFORM, type Platform } from "../site";

interface Entry {
  title: string;
  body: string;
}

export interface Copy {
  meta: { title: string; description: string; skip: string };
  header: {
    home: string;
    sectionsLabel: string;
    sections: { how: string; privacy: string; requirements: string; questions: string };
    star: string;
    download: string;
    languageLabel: string;
  };
  hero: { title: string; lead: string; download: string; code: string; note: string };
  card: {
    label: string;
    source: string;
    sourceLang: string;
    done: string;
    before: string;
    after: string;
    busy: string;
    waiting: string;
  };
  essentialsLabel: string;
  essentials: Entry[];
  how: { title: string; steps: Entry[]; imageAlt: string; imageNote: string };
  study: { title: string; lead: string; features: Entry[] };
  privacy: { title: string; promises: Entry[] };
  tiers: { title: string; lead: string; items: (Entry & { flame: number })[] };
  questions: { title: string; items: { question: string; answer: string }[] };
  download: {
    title: string;
    primary: Record<Platform, string>;
    secondary: Record<Platform, string>;
    note: string;
    noteWithVersion: string;
    allReleases: string;
  };
  footer: { madeBy: string; star: string; license: string; issue: string };
}

export const es: Copy = {
  meta: {
    title: "Iris · Lee cualquier documento en tu idioma",
    description:
      "Iris traduce libros, artículos e informes mientras los lees, con una IA que corre en tu equipo. Sin cuentas, sin nube y sin internet.",
    skip: "Saltar al contenido",
  },
  header: {
    home: "Iris, inicio",
    sectionsLabel: "Secciones",
    sections: { how: "Cómo funciona", privacy: "Privacidad", requirements: "Requisitos", questions: "Preguntas" },
    star: "Estrella en GitHub",
    download: "Descargar",
    languageLabel: "English",
  },
  hero: {
    title: "Lee cualquier documento en tu idioma",
    lead: "Iris traduce libros, artículos e informes mientras los lees, con una IA que corre en tu equipo. Sin cuentas, sin nube y sin internet.",
    download: "Descargar gratis",
    code: "Ver el código en GitHub",
    note: "Para Windows, macOS y Linux. Código abierto.",
  },
  card: {
    label: "Ejemplo de Iris traduciendo un párrafo mientras lees",
    source: "Foundations of Data Systems, página 42",
    sourceLang: "en",
    done: "Un sistema de almacenamiento hace dos cosas: guarda los datos que le das y te los devuelve cuando se los pides.",
    before: "To choose a storage engine well, it helps to understand what happens under the hood.",
    after: "Para elegir bien un motor de almacenamiento, conviene entender qué ocurre por dentro.",
    busy: "Many databases rely on a log, an append-only file.",
    waiting: "An index is an additional structure derived from the data.",
  },
  essentialsLabel: "Lo esencial",
  essentials: [
    { title: "Privacidad total", body: "Tus documentos, el texto y las traducciones nunca salen de tu equipo." },
    { title: "Funciona sin internet", body: "Solo lo necesitas una vez, para descargar la app y el modelo." },
    { title: "Traduce mientras lees", body: "Empieza por la página que tienes delante y va unas páginas por delante de ti." },
  ],
  how: {
    title: "Abres un documento y empiezas a leer",
    steps: [
      { title: "Abre un PDF, Word o EPUB", body: "Arrástralo a la ventana. Se abre al instante, también si es un libro escaneado." },
      {
        title: "Iris traduce por delante",
        body: "Traduce primero la página que lees y prepara las siguientes. Lo traducido se guarda y no se repite.",
      },
      {
        title: "Lee, corrige y exporta",
        body: "Toca un párrafo para ver el original, fija términos en tu glosario y llévate el documento a EPUB, PDF, HTML o Markdown.",
      },
    ],
    imageAlt: "Iris en modo doble: la página original del PDF a la izquierda y su traducción al español a la derecha.",
    imageNote: "El modo doble muestra la página original junto a su traducción, con el desplazamiento sincronizado.",
  },
  study: {
    title: "Hecho para estudiar, no solo para leer",
    lead: "La traducción es tuya: la ajustas, la fijas y la reutilizas en todos tus documentos.",
    features: [
      { title: "Glosario global y por documento", body: "Cada término se traduce siempre igual." },
      { title: "Edita cualquier párrafo", body: "Tu versión se respeta aunque cambies de modelo." },
      { title: "Modo doble", body: "Original y traducción, lado a lado, sincronizados." },
      { title: "Libros escaneados", body: "Reconoce el texto con OCR y marca los párrafos dudosos." },
      { title: "PDF, Word, EPUB y más", body: "También ODT, Markdown, HTML y texto plano." },
      { title: "Tus propios modelos", body: "Usa los de Iris o conecta LM Studio y Ollama." },
      { title: "Claro, sepia y oscuro", body: "Tipografía de libro pensada para leer horas." },
      { title: "Todo configurable", body: "Rutas, GPU, instrucciones al modelo, en un config.toml." },
    ],
  },
  privacy: {
    title: "Tus documentos nunca salen de tu equipo",
    promises: [
      { title: "Sin cuentas.", body: "Abres la app y lees; no hay registro." },
      { title: "Sin servidores.", body: "La IA corre en tu GPU o tu procesador." },
      { title: "Sin rastreo del contenido.", body: "Iris no envía nada de lo que lees." },
      { title: "Código abierto.", body: "Cualquiera puede revisar lo que hace." },
    ],
  },
  tiers: {
    title: "Funciona en tu equipo, tal como es",
    lead: "Iris revisa tu equipo y te recomienda un nivel. Con más potencia, más natural suena la traducción.",
    items: [
      { title: "Básico", flame: 48, body: "Cualquier equipo con 8 GB de RAM. Rápido y algo literal; solo del inglés al español." },
      { title: "Medio", flame: 70, body: "GPU integrada y 16 GB de RAM. Prosa natural." },
      { title: "Alto", flame: 94, body: "GPU con 8 GB de VRAM o Mac con chip M. Estilo de libro." },
      { title: "Máximo", flame: 118, body: "GPU con 12 GB de VRAM o Mac con 32 GB. La mejor calidad en local." },
    ],
  },
  questions: {
    title: "Preguntas",
    items: [
      { question: "¿Es gratis?", answer: "Sí. Iris es de código abierto con licencia MIT, y los modelos que recomienda también son abiertos." },
      { question: "¿Necesito internet?", answer: "Solo para descargar la app y el modelo. Después funciona sin conexión." },
      {
        question: "¿Qué idiomas traduce?",
        answer:
          "Traduce a español, inglés, francés, alemán, portugués e italiano, desde decenas de idiomas de origen. El nivel Básico solo traduce del inglés al español.",
      },
      {
        question: "¿Qué tan buena es la traducción?",
        answer: "Depende del nivel que permita tu equipo. En todos puedes corregir párrafos y fijar términos en el glosario.",
      },
      {
        question: "¿Sirve con libros escaneados?",
        answer: "Sí. Iris reconoce el texto de cada página con OCR, marca los párrafos que leyó con poca confianza y luego los traduce.",
      },
      {
        question: "¿Cuánto pesa?",
        answer: "El instalador pesa unos 60 MB. El modelo se descarga aparte, desde la app: entre 300 MB y 8 GB según el nivel.",
      },
    ],
  },
  download: {
    title: "Enciende tu primer documento",
    primary: {
      [PLATFORM.WINDOWS]: "Descargar para Windows",
      [PLATFORM.MACOS]: "Descargar para macOS",
      [PLATFORM.LINUX]: "Descargar para Linux",
    },
    secondary: { [PLATFORM.WINDOWS]: "Windows", [PLATFORM.MACOS]: "macOS", [PLATFORM.LINUX]: "Linux" },
    note: "Se actualiza sola.",
    noteWithVersion: "Se actualiza sola. Versión {version}.",
    allReleases: "Ver todas las versiones",
  },
  footer: {
    madeBy: "Hecho por",
    star: "Dale una estrella en GitHub",
    license: "Licencia",
    issue: "Reportar un problema",
  },
};
