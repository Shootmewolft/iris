import { PLATFORM } from "../site";
import type { Copy } from "./es";

export const en: Copy = {
  meta: {
    title: "Iris · Read any document in your language",
    description:
      "Iris translates books, articles and reports while you read them, with an AI that runs on your computer. No accounts, no cloud and no internet.",
    skip: "Skip to content",
  },
  header: {
    home: "Iris, home",
    sectionsLabel: "Sections",
    sections: { how: "How it works", privacy: "Privacy", requirements: "Requirements", questions: "Questions" },
    star: "Star on GitHub",
    download: "Download",
    languageLabel: "Español",
  },
  hero: {
    title: "Read any document in your language",
    lead: "Iris translates books, articles and reports while you read them, with an AI that runs on your computer. No accounts, no cloud and no internet.",
    download: "Download for free",
    code: "View the code on GitHub",
    note: "For Windows, macOS and Linux. Open source.",
  },
  card: {
    label: "Iris translating a paragraph while you read",
    source: "Grundlagen der Datensysteme, page 42",
    sourceLang: "de",
    done: "A storage system does two things: it keeps the data you give it and gives it back when you ask for it.",
    before: "Um eine Speicher-Engine gut auszuwählen, hilft es zu verstehen, was im Inneren passiert.",
    after: "To choose a storage engine well, it helps to understand what happens under the hood.",
    busy: "Viele Datenbanken stützen sich auf ein Log, eine Datei, an die nur angehängt wird.",
    waiting: "Ein Index ist eine zusätzliche Struktur, die aus den Daten abgeleitet wird.",
  },
  essentialsLabel: "The essentials",
  essentials: [
    { title: "Fully private", body: "Your documents, their text and the translations never leave your computer." },
    { title: "Works offline", body: "You need internet once, to download the app and the model." },
    { title: "Translates as you read", body: "It starts with the page in front of you and stays a few pages ahead." },
  ],
  how: {
    title: "Open a document and start reading",
    steps: [
      { title: "Open a PDF, Word or EPUB file", body: "Drop it on the window. It opens at once, even if it is a scanned book." },
      {
        title: "Iris translates ahead",
        body: "It translates the page you are reading first and prepares the next ones. What is translated is saved and never repeated.",
      },
      {
        title: "Read, correct and export",
        body: "Tap a paragraph to see the original, pin terms in your glossary and take the document with you as EPUB, PDF, HTML or Markdown.",
      },
    ],
    imageAlt: "Iris in dual mode: the original PDF page on the left and its Spanish translation on the right.",
    imageNote: "Dual mode shows the original page next to its translation, with synchronized scrolling.",
  },
  study: {
    title: "Made for studying, not only reading",
    lead: "The translation is yours: you adjust it, pin it and reuse it across all your documents.",
    features: [
      { title: "Global and per-document glossary", body: "Each term is always translated the same way." },
      { title: "Edit any paragraph", body: "Your version stays even if you switch models." },
      { title: "Dual mode", body: "Original and translation side by side, in sync." },
      { title: "Scanned books", body: "Recognizes the text with OCR and flags doubtful paragraphs." },
      { title: "PDF, Word, EPUB and more", body: "Also ODT, Markdown, HTML and plain text." },
      { title: "Your own models", body: "Use the ones Iris offers or connect LM Studio and Ollama." },
      { title: "Light, sepia and dark", body: "Book typography made for hours of reading." },
      { title: "Fully configurable", body: "Paths, GPU, instructions for the model, in one config.toml." },
    ],
  },
  privacy: {
    title: "Your documents never leave your computer",
    promises: [
      { title: "No accounts.", body: "Open the app and read; there is no sign-up." },
      { title: "No servers.", body: "The AI runs on your GPU or your processor." },
      { title: "No content tracking.", body: "Iris sends nothing of what you read." },
      { title: "Open source.", body: "Anyone can check what it does." },
    ],
  },
  tiers: {
    title: "Works on your computer as it is",
    lead: "Iris checks your computer and recommends a tier. The more power, the more natural the translation reads.",
    items: [
      { title: "Basic", flame: 48, body: "Any computer with 8 GB of RAM. Fast and somewhat literal; English to Spanish only." },
      { title: "Medium", flame: 70, body: "Integrated GPU and 16 GB of RAM. Natural prose." },
      { title: "High", flame: 94, body: "GPU with 8 GB of VRAM or a Mac with an M chip. Book style." },
      { title: "Maximum", flame: 118, body: "GPU with 12 GB of VRAM or a Mac with 32 GB. The best local quality." },
    ],
  },
  questions: {
    title: "Questions",
    items: [
      { question: "Is it free?", answer: "Yes. Iris is open source under the MIT license, and the models it recommends are open too." },
      { question: "Do I need internet?", answer: "Only to download the app and the model. After that it works offline." },
      {
        question: "Which languages does it translate?",
        answer:
          "It translates into Spanish, English, French, German, Portuguese and Italian, from dozens of source languages. The Basic tier only translates English to Spanish.",
      },
      {
        question: "How good is the translation?",
        answer: "It depends on the tier your computer allows. On every tier you can correct paragraphs and pin terms in the glossary.",
      },
      {
        question: "Does it work with scanned books?",
        answer: "Yes. Iris recognizes the text of each page with OCR, flags the paragraphs it read with low confidence and then translates them.",
      },
      {
        question: "How big is it?",
        answer: "The installer is about 60 MB. The model downloads separately, from the app: between 300 MB and 8 GB depending on the tier.",
      },
    ],
  },
  download: {
    title: "Light up your first document",
    primary: {
      [PLATFORM.WINDOWS]: "Download for Windows",
      [PLATFORM.MACOS]: "Download for macOS",
      [PLATFORM.LINUX]: "Download for Linux",
    },
    secondary: { [PLATFORM.WINDOWS]: "Windows", [PLATFORM.MACOS]: "macOS", [PLATFORM.LINUX]: "Linux" },
    note: "Updates itself.",
    noteWithVersion: "Updates itself. Version {version}.",
    allReleases: "See all releases",
  },
  footer: {
    madeBy: "Made by",
    star: "Star it on GitHub",
    license: "License",
    issue: "Report a problem",
  },
};
