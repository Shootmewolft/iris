import en from "../../../messages/en.json";
import es from "../../../messages/es.json";

const SCHEMA_KEY = "$schema";

interface MessageVariant {
  readonly match: Record<string, string>;
}

type MessageValue = string | readonly MessageVariant[];

function messageKeys(messages: Record<string, MessageValue>): string[] {
  return Object.keys(messages)
    .filter((key) => key !== SCHEMA_KEY)
    .sort();
}

function texts(value: MessageValue): string[] {
  return typeof value === "string" ? [value] : value.flatMap((variant) => Object.values(variant.match));
}

describe("locale messages", () => {
  it("defines every key in both en and es", () => {
    expect(messageKeys(es)).toEqual(messageKeys(en));
  });

  it("has no empty message", () => {
    const empty = [...Object.entries(en), ...Object.entries(es)].filter(([, value]) =>
      texts(value as MessageValue).some((text) => text.trim() === ""),
    );
    expect(empty).toEqual([]);
  });
});
