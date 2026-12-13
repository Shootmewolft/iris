import argparse
import json
import random
import re
import secrets
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
CORPUS = REPO / "fixtures" / "phase0" / "paragraphs.jsonl"
RESULTS = Path(__file__).resolve().parent / "results"
WORK = Path.home() / ".local" / "share" / "iris-phase0"
LLAMA_SERVER = WORK / "bin" / "llama-b13171" / "llama-server"
MARIAN = WORK / "candle-target" / "release" / "examples" / "marian-mt"
MODELS = WORK / "models"

PAGES_PER_DOC = 3
CONTEXT_SIZE = 8192
HEALTH_TIMEOUT_S = 300
REQUEST_TIMEOUT_S = 900
MIN_LENGTH_RATIO = 0.4
PROBE_UNITS = 6
TARGET_LANG = "Spanish"
SOURCE_LANG = "English"

BACKEND = {"CPU": "cpu", "VULKAN": "vulkan"}
ENGINE = {"LLAMA": "llama", "OPUS": "opus"}
PROFILE = {"HY_MT": "hy-mt", "GENERIC": "generic"}
UNIT_KIND = {"TABLE": "table", "PARAGRAPH": "paragraph"}
MODE = {"PROBE": "probe", "FULL": "full", "REVIEW": "review"}

MODEL_SPECS = {
    "hy-mt2-1.8b": {"engine": ENGINE["LLAMA"], "file": "Hy-MT2-1.8B-Q4_K_M.gguf", "profile": PROFILE["HY_MT"], "tier": "medium"},
    "qwen3.5-4b": {"engine": ENGINE["LLAMA"], "file": "Qwen3.5-4B-Q4_K_M.gguf", "profile": PROFILE["GENERIC"], "tier": "medium"},
    "hy-mt2-7b": {"engine": ENGINE["LLAMA"], "file": "Hy-MT2-7B-Q4_K_M.gguf", "profile": PROFILE["HY_MT"], "tier": "high"},
    "opus-mt-en-es": {"engine": ENGINE["OPUS"], "profile": None, "tier": "basic"},
}

SAMPLING = {
    PROFILE["HY_MT"]: {"temperature": 0.7, "top_p": 0.6, "top_k": 20, "repeat_penalty": 1.05},
    PROFILE["GENERIC"]: {"temperature": 0.3, "top_p": 0.8, "top_k": 20, "repeat_penalty": 1.0, "chat_template_kwargs": {"enable_thinking": False}},
}

GLOSSARY = {
    "storage engine": "motor de almacenamiento",
    "append-only": "de solo anexión",
    "log": "registro",
    "throughput": "rendimiento",
    "closure": "closure",
}

GENERIC_PROMPT = """You are a professional translator of technical books.
Translate from {source_lang} to {target_lang}, neutral academic register.
Rules:
- Translate everything; do not summarize or omit.
- Keep as-is: code, formulas, URLs, proper names.
- Use this glossary: {glossary}
- Return only the translation.
Context (previous paragraph, already translated): {context}
Text: {text}"""

TABLE_INSTRUCTION = "Translate the values of this JSON object into {target_lang}. Keep every key, keep numbers, code and URLs unchanged, and return only the JSON object."
THINK_BLOCK = re.compile(r"<think>.*?</think>", re.DOTALL)
NUMERIC_CELL = re.compile(r"^[\d.,\s%()+\-–]+$")
SENTENCE_SPLIT = re.compile(r"(?<=[.!?][\"”’)]?)\s+(?=[\"“‘(]?[A-Z])")
JSON_OBJECT = re.compile(r"\{.*\}", re.DOTALL)


def load_units():
    return [unit for unit in map(json.loads, CORPUS.read_text(encoding="utf-8").splitlines()) if unit["translate"]]


def applied_terms(text):
    lowered = text.lower()
    return {term: target for term, target in GLOSSARY.items() if re.search(r"\b" + re.escape(term) + r"\b", lowered)}


def hy_mt_prompt(text, context, terms):
    parts = []
    if context:
        parts.append(f"[Background Information]\n{context}\n")
    if terms:
        parts.append("Reference the following translations:\n" + "\n".join(f"{term} translates to {target}" for term, target in terms.items()) + "\n")
    if context:
        parts.append(f"Please translate the following text into {TARGET_LANG}, taking the provided background information into consideration. Note that you must ONLY output the translated result without any additional explanation.\n\n[Source Text]\n{text}")
    else:
        parts.append(f"Translate the following text into {TARGET_LANG}. Note that you must ONLY output the translated result without any additional explanation:\n\n{text}")
    return "\n".join(parts)


def generic_prompt(text, context, terms):
    glossary = "; ".join(f"{term} → {target}" for term, target in terms.items()) or "(none)"
    return GENERIC_PROMPT.format(source_lang=SOURCE_LANG, target_lang=TARGET_LANG, glossary=glossary, context=context or "(none)", text=text)


PROMPT_BUILDERS = {PROFILE["HY_MT"]: hy_mt_prompt, PROFILE["GENERIC"]: generic_prompt}


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


class LlamaServer:
    def __init__(self, model_file, backend):
        self.port = free_port()
        self.api_key = secrets.token_hex(16)
        offload = ["-ngl", "99"] if backend == BACKEND["VULKAN"] else ["-ngl", "0", "--device", "none"]
        self.log = open(RESULTS / f"server-{model_file}-{backend}.log", "w")
        self.process = subprocess.Popen(
            [str(LLAMA_SERVER), "-m", str(MODELS / model_file), "--host", "127.0.0.1", "--port", str(self.port), "--api-key", self.api_key, "-c", str(CONTEXT_SIZE), "-np", "1", *offload],
            stdout=self.log, stderr=subprocess.STDOUT,
        )
        self.wait_healthy()

    def wait_healthy(self):
        deadline = time.time() + HEALTH_TIMEOUT_S
        while time.time() < deadline:
            if self.process.poll() is not None:
                raise RuntimeError("llama-server exited during startup")
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/health", timeout=5) as response:
                    if response.status == 200:
                        return
            except (urllib.error.URLError, ConnectionError):
                pass
            time.sleep(1)
        raise RuntimeError("llama-server did not become healthy")

    def complete(self, prompt, sampling):
        body = json.dumps({"messages": [{"role": "user", "content": prompt}], **sampling}).encode()
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}/v1/chat/completions", data=body, headers={"Content-Type": "application/json", "Authorization": f"Bearer {self.api_key}"})
        with urllib.request.urlopen(request, timeout=REQUEST_TIMEOUT_S) as response:
            payload = json.load(response)
        text = THINK_BLOCK.sub("", payload["choices"][0]["message"]["content"]).strip()
        return text, payload.get("timings", {})

    def peak_rss_mb(self):
        status = Path(f"/proc/{self.process.pid}/status").read_text()
        return int(re.search(r"VmHWM:\s+(\d+)", status).group(1)) // 1024

    def stop(self):
        self.process.terminate()
        self.process.wait(timeout=30)
        self.log.close()


def table_to_json(cells):
    return {f"r{row}c{col}": value for row, line in enumerate(cells) for col, value in enumerate(line) if not NUMERIC_CELL.match(value)}


def json_to_table(cells, translated):
    return [[translated.get(f"r{row}c{col}", value) for col, value in enumerate(line)] for row, line in enumerate(cells)]


def llama_unit(server, profile, unit, context):
    sampling = SAMPLING[profile]
    if unit["kind"] == UNIT_KIND["TABLE"]:
        source = json.dumps(table_to_json(unit["cells"]), ensure_ascii=False)
        prompt = TABLE_INSTRUCTION.format(target_lang=TARGET_LANG) + "\n\n" + source
        text, timings = server.complete(prompt, sampling)
        match = JSON_OBJECT.search(text)
        try:
            parsed = json.loads(match.group(0)) if match else {}
        except json.JSONDecodeError:
            parsed = {}
        expected = set(table_to_json(unit["cells"]))
        return {"cells": json_to_table(unit["cells"], parsed), "shape_ok": set(parsed) == expected, "raw": text}, timings
    terms = applied_terms(unit["text"])
    prompt = PROMPT_BUILDERS[profile](unit["text"], context, terms)
    text, timings = server.complete(prompt, sampling)
    if not text or len(text) < MIN_LENGTH_RATIO * len(unit["text"]):
        text, timings = server.complete(prompt, sampling)
        return {"text": text, "retried": True}, timings
    return {"text": text}, timings


def opus_translate(text):
    started = time.perf_counter()
    result = subprocess.run([str(MARIAN), "--cpu", "--which", "base", "--language-pair", "en-es", "--text", text], capture_output=True, text=True, check=True)
    return result.stdout.strip().splitlines()[-1].strip() if result.stdout.strip() else "", time.perf_counter() - started


def opus_unit(unit):
    if unit["kind"] == UNIT_KIND["TABLE"]:
        elapsed = 0.0
        translated = {}
        for key, value in table_to_json(unit["cells"]).items():
            translated[key], seconds = opus_translate(value)
            elapsed += seconds
        return {"cells": json_to_table(unit["cells"], translated), "shape_ok": True}, {"wall_ms": elapsed * 1000}
    sentences = SENTENCE_SPLIT.split(unit["text"])
    outputs, elapsed = [], 0.0
    for sentence in sentences:
        text, seconds = opus_translate(sentence)
        outputs.append(text)
        elapsed += seconds
    return {"text": " ".join(outputs), "sentences": len(sentences)}, {"wall_ms": elapsed * 1000}


def glossary_hits(unit, output):
    if "text" not in unit:
        return []
    lowered = output.get("text", "").lower()
    return [{"term": term, "expected": target, "hit": target.lower() in lowered} for term, target in applied_terms(unit["text"]).items()]


def run_config(model_id, backend, units, tag):
    spec = MODEL_SPECS[model_id]
    config_id = f"{model_id}-{backend}"
    out_path = RESULTS / f"{tag}-{config_id}.jsonl"
    server = LlamaServer(spec["file"], backend) if spec["engine"] == ENGINE["LLAMA"] else None
    records = []
    try:
        context_by_doc = {}
        for unit in units:
            started = time.perf_counter()
            if server:
                output, timings = llama_unit(server, spec["profile"], unit, context_by_doc.get(unit["doc"]))
            else:
                output, timings = opus_unit(unit)
            wall_ms = (time.perf_counter() - started) * 1000
            if unit["kind"] == UNIT_KIND["PARAGRAPH"]:
                context_by_doc[unit["doc"]] = output.get("text")
            record = {"config": config_id, "doc": unit["doc"], "seq": unit["seq"], "kind": unit["kind"], "wall_ms": round(wall_ms), "timings": timings, "glossary": glossary_hits(unit, output), **output}
            records.append(record)
            print(f"{config_id} {unit['doc']}#{unit['seq']} {wall_ms / 1000:.1f}s", flush=True)
        peak = server.peak_rss_mb() if server else None
    finally:
        if server:
            server.stop()
    out_path.write_text("\n".join(json.dumps(record, ensure_ascii=False) for record in records) + "\n", encoding="utf-8")
    return summarize(config_id, spec, backend, records, peak)


def summarize(config_id, spec, backend, records, peak):
    per_doc = {}
    for record in records:
        per_doc.setdefault(record["doc"], 0)
        per_doc[record["doc"]] += record["wall_ms"]
    speeds = [record["timings"]["predicted_per_second"] for record in records if record["timings"].get("predicted_per_second")]
    hits = [hit["hit"] for record in records for hit in record["glossary"]]
    return {
        "config": config_id,
        "tier": spec["tier"],
        "backend": backend,
        "units": len(records),
        "seconds_per_page": {doc: round(ms / 1000 / PAGES_PER_DOC, 1) for doc, ms in per_doc.items()},
        "tokens_per_second": round(sum(speeds) / len(speeds), 1) if speeds else None,
        "peak_rss_mb": peak,
        "glossary_adherence": f"{sum(hits)}/{len(hits)}",
        "table_shape_ok": [record.get("shape_ok") for record in records if record["kind"] == UNIT_KIND["TABLE"]],
        "retries": sum(1 for record in records if record.get("retried")),
    }


def write_summary(name, summaries):
    path = RESULTS / f"summary-{name}.json"
    path.write_text(json.dumps(summaries, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps(summaries, indent=2, ensure_ascii=False))


def review():
    units = {(unit["doc"], unit["seq"]): unit for unit in load_units()}
    outputs = {}
    for path in sorted(RESULTS.glob("full-*.jsonl")):
        for record in map(json.loads, path.read_text(encoding="utf-8").splitlines()):
            outputs.setdefault((record["doc"], record["seq"]), []).append(record)
    rng = random.Random(len(outputs))
    key, lines = {}, ["# Phase 0 blind review", "", "Score each translation 1–5 for accuracy, fluency, terminology, completeness and preservation in `scores.csv`. Model names are hidden in `review-key.json`; do not open it until you finish.", ""]
    for (doc, seq), records in sorted(outputs.items()):
        unit = units[(doc, seq)]
        rng.shuffle(records)
        lines += [f"## {doc} #{seq} ({unit['kind']})", "", "**Original**", "", render(unit), ""]
        for letter, record in zip("ABCDEFGH", records):
            key[f"{doc}#{seq}{letter}"] = record["config"]
            lines += [f"**{letter}**", "", render(record), ""]
    (RESULTS / "review.md").write_text("\n".join(lines), encoding="utf-8")
    (RESULTS / "review-key.json").write_text(json.dumps(key, indent=2) + "\n", encoding="utf-8")
    header = "item,accuracy,fluency,terminology,completeness,preservation\n"
    (RESULTS / "scores.csv").write_text(header + "".join(f"{item},,,,,\n" for item in key), encoding="utf-8")
    print(f"review items: {len(key)}")


def render(item):
    if "cells" in item:
        return "\n".join("| " + " | ".join(row) + " |" for row in item["cells"])
    return "> " + item.get("text", "")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=list(MODE.values()))
    parser.add_argument("--models", nargs="+", default=list(MODEL_SPECS))
    parser.add_argument("--backends", nargs="+", default=list(BACKEND.values()))
    args = parser.parse_args()
    RESULTS.mkdir(parents=True, exist_ok=True)
    if args.mode == MODE["REVIEW"]:
        review()
        return
    units = load_units()
    if args.mode == MODE["PROBE"]:
        probe_units = [unit for unit in units if unit["kind"] == UNIT_KIND["PARAGRAPH"]][:PROBE_UNITS]
        summaries = [run_config(model, backend, probe_units, MODE["PROBE"]) for model in args.models if MODEL_SPECS[model]["engine"] == ENGINE["LLAMA"] for backend in args.backends]
        write_summary(MODE["PROBE"], summaries)
        return
    summaries = []
    for model in args.models:
        backends = args.backends if MODEL_SPECS[model]["engine"] == ENGINE["LLAMA"] else [BACKEND["CPU"]]
        summaries += [run_config(model, backend, units, MODE["FULL"]) for backend in backends]
    write_summary(MODE["FULL"] + "-" + "-".join(args.models), summaries)


if __name__ == "__main__":
    sys.exit(main())
