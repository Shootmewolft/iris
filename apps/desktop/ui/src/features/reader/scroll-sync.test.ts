import { syncedScrollTop } from "./scroll-sync";

describe("syncedScrollTop", () => {
  it("keeps the same relative position in the other pane", () => {
    expect(syncedScrollTop({ scrollTop: 250, scrollHeight: 1_500, clientHeight: 500 }, { scrollHeight: 3_000, clientHeight: 1_000 })).toBe(500);
  });

  it("stays at the top when the source cannot scroll", () => {
    expect(syncedScrollTop({ scrollTop: 0, scrollHeight: 500, clientHeight: 500 }, { scrollHeight: 2_000, clientHeight: 500 })).toBe(0);
  });

  it("stays at the top when the target cannot scroll", () => {
    expect(syncedScrollTop({ scrollTop: 400, scrollHeight: 1_400, clientHeight: 500 }, { scrollHeight: 400, clientHeight: 500 })).toBe(0);
  });
});
