import type { ConversionResult, FractionStyle, Language } from "typtwin-wasm";
export type { ConversionResult, Diagnostic, FractionStyle, Language } from "typtwin-wasm";

export interface ConversionInput {
  from: Language;
  source: string;
  fractionStyle: FractionStyle;
  dropUnsupported: boolean;
  latexCompat: boolean;
}

export interface Request {
  id: number;
  input: ConversionInput;
}

export interface Reply {
  id: number;
  result: ConversionResult;
}
