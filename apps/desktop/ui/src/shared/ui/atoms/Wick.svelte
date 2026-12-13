<script lang="ts">
  import { m } from "../../i18n";
  import { WICK_MOTION_CLASS, WICK_STATE, WICK_STATE_CLASS, type WickState } from "./wick-state";

  interface Props {
    state: WickState;
    animated?: boolean;
  }

  let { state, animated = true }: Props = $props();

  const LABEL: Record<WickState, () => string> = {
    [WICK_STATE.QUEUED]: () => m["reader.wick.queued"](),
    [WICK_STATE.TRANSLATING]: () => m["reader.wick.translating"](),
    [WICK_STATE.TRANSLATED]: () => m["reader.wick.translated"](),
    [WICK_STATE.EDITED]: () => m["reader.wick.edited"](),
    [WICK_STATE.STALE]: () => m["reader.wick.stale"](),
    [WICK_STATE.ERROR]: () => m["reader.wick.error"](),
  };

  const motionClass = $derived(
    state === WICK_STATE.TRANSLATING ? (animated ? WICK_MOTION_CLASS.FLICKER : WICK_MOTION_CLASS.STILL) : undefined,
  );
</script>

<span
  role="img"
  aria-label={LABEL[state]()}
  class={["min-h-4 w-wick flex-none self-stretch rounded-mark", WICK_STATE_CLASS[state], motionClass]}
></span>
