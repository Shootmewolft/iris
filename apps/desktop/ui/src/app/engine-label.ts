const ENGINE_ID_SEPARATOR = ":";

export function engineLabel(engineId: string): string {
  const parts = engineId.split(ENGINE_ID_SEPARATOR).filter((part) => part.length > 0);
  return parts.at(-1) ?? engineId;
}
