// DPI changes a mouse makes on its own (its DPI button), for the on-screen toast.
// The driver that just read a mouse stays subscribed instead of closing; only
// drivers with onDpiStageChange (Logitech in onboard mode) can report them. It
// sends nothing while idle; one DPI read per press, under the device lock.

import { withHidOpenLock } from "./native-hid/hid-open-lock";

export type DpiChange = { key: string; stage: number; dpi: number | null };

const watching = new Map<string, () => Promise<void>>();
const pending: DpiChange[] = [];
let wake: (() => void) | null = null;

/** Keeps `client` listening for `key` when it can report DPI changes, replacing the
 * previous one for that key. False when it cannot: the caller closes it as usual. */
export function watchDpi(key: string, client: any, stages: readonly number[] | undefined): boolean {
  if (typeof client?.onDpiStageChange !== "function") return false;
  const unsubscribe = client.onDpiStageChange(async (stage: number) => {
    // The event names only the stage, so ask the mouse for the DPI itself (one
    // request, under the same lock every other operation takes).
    const dpi = typeof client.readCurrentDpi === "function"
      ? await withHidOpenLock(key, () => client.readCurrentDpi()).catch(() => null)
      : stages?.[stage] ?? null;
    pending.push({ key, stage, dpi });
    if (pending.length > 16) pending.shift();
    wake?.();
  });
  const previous = watching.get(key);
  watching.set(key, async () => {
    unsubscribe();
    await client.close().catch(() => undefined);
  });
  void previous?.();
  return true;
}

/** The next DPI change any watched mouse reports; waits until there is one. */
export async function nextDpiChange(): Promise<DpiChange> {
  while (pending.length === 0) await new Promise<void>((resolve) => { wake = resolve; });
  wake = null;
  return pending.shift()!;
}
