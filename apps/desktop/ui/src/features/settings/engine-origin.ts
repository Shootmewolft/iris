import type { DiscoveredServer, EngineChoiceDto, EngineStatusDto, ModelDto } from "../../shared/ipc";
import { m } from "../../shared/i18n";
import { ENGINE_ORIGIN, choiceFor, toDetectedServer } from "../engines/engines-mapping";
import { SERVER_NAME } from "../engines/server-labels";
import { ENGINE_SOURCE } from "../engines/types";

export const ORIGIN_KIND = {
  CATALOG: "catalog",
  SERVER: "server",
} as const;

const VALUE_SEPARATOR = "|";
const INSTALLED_STATE = "installed";

export type OriginChoice =
  | { readonly kind: typeof ORIGIN_KIND.CATALOG; readonly model: ModelDto }
  | { readonly kind: typeof ORIGIN_KIND.SERVER; readonly server: DiscoveredServer; readonly model: string };

export interface OriginOption {
  readonly value: string;
  readonly choice: OriginChoice;
}

function serverValue(server: DiscoveredServer, model: string): string {
  return [ORIGIN_KIND.SERVER, server.baseUrl, model].join(VALUE_SEPARATOR);
}

function catalogValue(modelId: string): string {
  return [ORIGIN_KIND.CATALOG, modelId].join(VALUE_SEPARATOR);
}

export function originOptions(models: readonly ModelDto[], servers: readonly DiscoveredServer[]): OriginOption[] {
  const catalog = models
    .filter((model) => model.state.kind === INSTALLED_STATE && model.supportsPair)
    .map((model) => ({ value: catalogValue(model.id), choice: { kind: ORIGIN_KIND.CATALOG, model } as const }));
  const external = servers.flatMap((server) =>
    server.models.map((model) => ({
      value: serverValue(server, model),
      choice: { kind: ORIGIN_KIND.SERVER, server, model } as const,
    })),
  );
  return [...catalog, ...external];
}

export function currentOrigin(
  options: readonly OriginOption[],
  activeModel: string | null,
  status: EngineStatusDto | null,
): string | null {
  const match = options.find(({ choice }) =>
    choice.kind === ORIGIN_KIND.CATALOG
      ? choice.model.id === activeModel
      : activeModel === null && status?.origin === choice.server.origin && status.model === choice.model,
  );
  return match?.value ?? null;
}

export function serverChoice(option: OriginOption, targetLang: string): EngineChoiceDto | null {
  if (option.choice.kind !== ORIGIN_KIND.SERVER) return null;
  return choiceFor(
    { source: ENGINE_SOURCE.SERVER, serverId: option.choice.server.baseUrl, model: option.choice.model, targetLang },
    [option.choice.server],
  );
}

export function originLabel(option: OriginOption): string {
  if (option.choice.kind === ORIGIN_KIND.CATALOG) return option.choice.model.displayName;
  const server = SERVER_NAME[toDetectedServer(option.choice.server).kind]();
  return m["settings.origin.server"]({ model: option.choice.model, server });
}

export function runsBuiltIn(activeModel: string | null, status: EngineStatusDto | null): boolean {
  return activeModel !== null || !status?.origin || status.origin === ENGINE_ORIGIN.SIDECAR;
}
