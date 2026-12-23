import type { ConversionInput, ConversionResult, Reply, Request } from "./protocol";

export type {
  ConversionInput,
  ConversionResult,
  Diagnostic,
  FractionStyle,
  Language,
} from "./protocol";

/** One worker per playground. A trap invalidates the instance, so retry with a
 * fresh worker on the next edit. Source buffers never leave the browser. */
export function createConverter() {
  let worker: Worker | undefined;
  let nextId = 0;
  const pending = new Map<
    number,
    {
      resolve: (result: ConversionResult) => void;
      reject: (reason: Error) => void;
    }
  >();

  function dispose() {
    worker?.terminate();
    worker = undefined;
    for (const { reject } of pending.values())
      reject(new Error("Conversion unavailable. Try again."));
    pending.clear();
  }

  function start() {
    const instance = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
    instance.onmessage = ({ data }: MessageEvent<Reply | null>) => {
      if (!data) return dispose();
      pending.get(data.id)?.resolve(data.result);
      pending.delete(data.id);
    };
    instance.onerror = instance.onmessageerror = dispose;
    return instance;
  }

  function convert(input: ConversionInput) {
    return new Promise<ConversionResult>((resolve, reject) => {
      worker ??= start();
      const id = nextId++;
      pending.set(id, { resolve, reject });
      worker.postMessage({ id, input } satisfies Request);
    });
  }

  return { convert, dispose };
}
