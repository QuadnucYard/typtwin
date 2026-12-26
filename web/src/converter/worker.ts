import init, { convert } from "typtwin-wasm";
import wasmUrl from "typtwin-wasm/typtwin_wasm_bg.wasm?url";

import type { ConversionResult, Request, Reply } from "./protocol";

// Install the handler synchronously. Messages can arrive while the module
// is downloading, and a top-level await here would lose the first edit.
let ready: ReturnType<typeof init> | undefined;
self.onmessage = async ({ data }: MessageEvent<Request>) => {
  const {
    id,
    input: { from, source, fractionStyle, dropUnsupported, latexCompat },
  } = data;
  try {
    ready ??= init({ module_or_path: wasmUrl });
    await ready;
    const result = convert(
      from,
      source,
      fractionStyle,
      dropUnsupported,
      latexCompat,
    ) satisfies ConversionResult;
    self.postMessage({ id, result } satisfies Reply);
  } catch {
    // Initialization failures and Wasm traps invalidate the whole instance.
    self.postMessage(null);
  }
};
