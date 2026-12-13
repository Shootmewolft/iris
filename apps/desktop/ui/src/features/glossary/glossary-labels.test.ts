import { m } from "../../shared/i18n";
import { globalTabLabel, requeuedLabel } from "./glossary-labels";

describe("glossary labels", () => {
  it("names the global tab with its term count", () => {
    expect(globalTabLabel(12)).toBe(m["glossary.tabGlobal"]({ count: 12 }));
    expect(globalTabLabel(1)).toBe(m["glossary.tabGlobalOne"]());
  });

  it("says how many paragraphs a change is retranslating", () => {
    expect(requeuedLabel(21)).toBe(m["glossary.change.requeued"]({ count: 21 }));
    expect(requeuedLabel(1)).toBe(m["glossary.change.requeuedOne"]());
  });
});
