import type { DiscoveredServer, EngineOriginDto } from "../../shared/ipc";
import { ENGINE_ORIGIN, toDetectedServer } from "./engines-mapping";
import { LOCAL_SERVER_KIND, type DetectedServer, type LocalServerKind } from "./types";

const KNOWN_SERVERS: readonly { readonly kind: LocalServerKind; readonly origin: EngineOriginDto; readonly baseUrl: string }[] = [
  { kind: LOCAL_SERVER_KIND.LM_STUDIO, origin: ENGINE_ORIGIN.LM_STUDIO, baseUrl: "http://127.0.0.1:1234" },
  { kind: LOCAL_SERVER_KIND.OLLAMA, origin: ENGINE_ORIGIN.OLLAMA, baseUrl: "http://127.0.0.1:11434" },
];

const SCHEME_PATTERN = /^[a-z][a-z\d+.-]*:\/\//i;
const TRAILING_SLASHES_PATTERN = /\/+$/;
const API_VERSION_SUFFIX_PATTERN = /\/v1$/i;

export function hostLabel(baseUrl: string): string {
  return baseUrl.replace(SCHEME_PATTERN, "").replace(TRAILING_SLASHES_PATTERN, "");
}

function withHostLabel(server: DetectedServer): DetectedServer {
  return { ...server, host: hostLabel(server.host) };
}

export function localServerRows(discovered: readonly DiscoveredServer[], added: readonly DiscoveredServer[]): DetectedServer[] {
  const known = KNOWN_SERVERS.map((server): DetectedServer => {
    const found = discovered.find((candidate) => candidate.origin === server.origin);
    return found
      ? withHostLabel(toDetectedServer(found))
      : { id: server.baseUrl, kind: server.kind, host: hostLabel(server.baseUrl), reachable: false, models: [] };
  });
  return [...known, ...added.map((server) => withHostLabel(toDetectedServer(server)))];
}

export function customBaseUrl(raw: string): string | null {
  const trimmed = raw.trim().replace(TRAILING_SLASHES_PATTERN, "").replace(API_VERSION_SUFFIX_PATTERN, "");
  return trimmed === "" ? null : trimmed;
}
