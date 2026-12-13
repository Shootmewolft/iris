import { ERROR_CODE, type ErrorCode } from "../../shared/ipc";
import { m } from "../../shared/i18n";

export const EDIT_FAILURE = {
  ENGINE: "engine",
  OUTPUT: "output",
  EMPTY: "empty",
  SAVE: "save",
} as const;

export type EditFailure = (typeof EDIT_FAILURE)[keyof typeof EDIT_FAILURE];

export type RetranslateOutcome = { readonly text: string } | { readonly failure: EditFailure };

export const EDIT_FAILURE_MESSAGE: Record<EditFailure, () => string> = {
  [EDIT_FAILURE.ENGINE]: () => m["reader.edit.engineError"](),
  [EDIT_FAILURE.OUTPUT]: () => m["reader.edit.retranslateError"](),
  [EDIT_FAILURE.EMPTY]: () => m["reader.edit.emptyError"](),
  [EDIT_FAILURE.SAVE]: () => m["reader.edit.saveError"](),
};

export function retranslateFailureFor(code: ErrorCode | undefined): EditFailure {
  if (code === ERROR_CODE.RETRANSLATION_FAILED) {
    return EDIT_FAILURE.OUTPUT;
  }
  return code === ERROR_CODE.ENGINE_UNREACHABLE ? EDIT_FAILURE.ENGINE : EDIT_FAILURE.SAVE;
}
