import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { formatBytes } from "../../shared/i18n/format";
import type { HardwareDto, ModelDto } from "../../shared/ipc";
import { MODEL_STATE, TIER, TIER_TITLE } from "../models";
import TierStep from "./TierStep.svelte";
import type { TierChoice } from "./types";

const GB = 1_000_000_000;

const HARDWARE: HardwareDto = {
  totalRamBytes: 16 * GB,
  availableRamBytes: 10 * GB,
  cpuLogicalCores: 8,
  gpuName: "Radeon",
  gpuKind: "discrete",
  vramBytes: 8 * GB,
  freeDiskBytes: 200 * GB,
};

function model(id: string, tier: TierChoice["tier"], sizeBytes: number): ModelDto {
  return {
    id,
    displayName: id,
    tier,
    role: "primary",
    format: tier === TIER.BASIC ? "opusMt" : "gguf",
    license: "apache2",
    attributionRequired: false,
    sizeBytes,
    pairs: null,
    supportsPair: true,
    state: { kind: MODEL_STATE.AVAILABLE },
    fits: tier !== TIER.MAX,
    recommended: tier === TIER.HIGH,
    preferred: false,
    active: false,
  };
}

const INSTALLED_BASIC: ModelDto = { ...model("basic", TIER.BASIC, 300_000_000), state: { kind: MODEL_STATE.INSTALLED } };

const CHOICES: readonly TierChoice[] = [
  { tier: TIER.BASIC, fits: true, recommended: false, model: INSTALLED_BASIC },
  { tier: TIER.MEDIUM, fits: true, recommended: false, model: model("medium", TIER.MEDIUM, GB) },
  { tier: TIER.HIGH, fits: true, recommended: true, model: model("high", TIER.HIGH, 5 * GB) },
  { tier: TIER.MAX, fits: false, recommended: false, model: model("max", TIER.MAX, 8 * GB) },
];

function renderStep(selected: TierChoice["tier"] = TIER.HIGH) {
  const handlers = { onSelect: vi.fn(), onConfirm: vi.fn(), onConnectExternal: vi.fn() };
  render(TierStep, { step: 2, hardware: HARDWARE, choices: CHOICES, selected, basicMeanwhile: true, ...handlers });
  return handlers;
}

describe("TierStep", () => {
  it("downloads the selected tier and explains reading on Basic meanwhile", async () => {
    const user = userEvent.setup();
    const { onConfirm } = renderStep();

    expect(screen.getByText(m["onboarding.tier.meanwhile"]())).toBeInTheDocument();
    await user.click(
      screen.getByRole("button", { name: m["onboarding.tier.download"]({ tier: TIER_TITLE[TIER.HIGH](), size: formatBytes(5 * GB) }) }),
    );

    expect(onConfirm).toHaveBeenCalledExactlyOnceWith("high");
  });

  it("keeps Basic as the secondary choice", async () => {
    const user = userEvent.setup();
    const { onConfirm } = renderStep();

    await user.click(screen.getByRole("button", { name: m["onboarding.tier.keepBasic"]() }));

    expect(onConfirm).toHaveBeenCalledExactlyOnceWith("basic");
  });

  it("selects another tier on the flame scale", async () => {
    const user = userEvent.setup();
    const { onSelect } = renderStep();

    await user.click(screen.getByRole("radio", { name: TIER_TITLE[TIER.MAX]() }));

    expect(onSelect).toHaveBeenCalledExactlyOnceWith(TIER.MAX);
  });

  it("describes every tier with its catalog size and marks installed, recommended and too-large tiers", () => {
    renderStep();

    expect(screen.getByText(m["onboarding.tier.basic.description"]({ size: formatBytes(300_000_000) }))).toBeInTheDocument();
    expect(screen.getByText(m["onboarding.tier.medium.description"]({ size: formatBytes(GB) }))).toBeInTheDocument();
    expect(screen.getByText(m["onboarding.tier.high.description"]({ size: formatBytes(5 * GB) }))).toBeInTheDocument();
    expect(screen.getByText(m["onboarding.tier.max.description"]({ size: formatBytes(8 * GB) }))).toBeInTheDocument();
    expect(screen.getByText(m["models.tier.installed"]())).toBeInTheDocument();
    expect(screen.getByText(m["models.tier.recommended"]())).toBeInTheDocument();
    expect(screen.getByText(m["models.tier.aboveHardware"]())).toBeInTheDocument();
  });

  it("marks the selected tier on the scale", () => {
    renderStep(TIER.MEDIUM);

    expect(screen.getByRole("radio", { name: TIER_TITLE[TIER.MEDIUM]() })).toHaveAttribute("aria-checked", "true");
    expect(screen.getByRole("radio", { name: TIER_TITLE[TIER.HIGH]() })).toHaveAttribute("aria-checked", "false");
  });

  it("states the hardware and the tier that keeps ahead in one sentence", () => {
    renderStep();

    expect(
      screen.getByText(
        m["onboarding.tier.intro"]({
          hardware: m["models.hardware.summary.gpuVram"]({
            vram: formatBytes(8 * GB),
            ram: formatBytes(16 * GB),
            disk: m["models.hardware.summary.disk"]({ size: formatBytes(200 * GB) }),
          }),
          tier: TIER_TITLE[TIER.HIGH](),
        }),
      ),
    ).toBeInTheDocument();
  });

  it("offers connecting local servers from an inline link", async () => {
    const user = userEvent.setup();
    const { onConnectExternal } = renderStep();

    await user.click(screen.getByRole("button", { name: m["onboarding.tier.externalLink"]() }));

    expect(onConnectExternal).toHaveBeenCalledOnce();
  });
});
