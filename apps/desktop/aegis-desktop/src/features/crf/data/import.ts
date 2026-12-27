import { useMutation } from "@tanstack/react-query";

import { api } from "../../../shared/api";
import type { ApiError, CrfEdcType, CrfVersion } from "../../../shared/api";

export interface ImportAlsInput {
  name: string;
  projectCode: string;
  filepath: string;
  edcType: CrfEdcType;
  /**
   * Whether the version being made is the one in force. The import
   * carries it: the server's create never sets the flag, so the import
   * asks for it afterwards — once the version's forms are in.
   */
  active: boolean;
}

export function useImportAls() {
  return useMutation<CrfVersion, ApiError, ImportAlsInput>({
    mutationFn: ({ name, projectCode, filepath, edcType, active }) =>
      api.importAls(name, projectCode, filepath, edcType, active),
  });
}