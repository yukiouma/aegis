import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  api,
  type ApiError,
  type CrfVersion,
  type SetCrfVersionActiveInput,
  type UpdateCrfVersionInput,
} from "../../../shared/api";
import { queryKeys } from "../../../shared/query/keys";

/**
 * The project's CRF versions.
 *
 * A **CRF version** may be active — the version of the design in force
 * — and at most one in a project is, so the list carries the flag that
 * says which.
 */
export function useListCrfVersions(projectCode: string | null) {
  return useQuery<CrfVersion[], ApiError>({
    queryKey: queryKeys.crf.versionsByProject(projectCode ?? ""),
    queryFn: () => api.listCrfVersions(projectCode!),
    enabled: projectCode != null && projectCode !== "",
  });
}

/**
 * Rename a CRF version.
 *
 * The rename is a write of its own: the `active` flag has one write
 * path on the server, and the general update of a version leaves it
 * alone. The body carries the name and nothing else.
 */
export function useUpdateCrfVersion(projectCode: string) {
  const qc = useQueryClient();
  return useMutation<
    CrfVersion,
    ApiError,
    { id: number; body: UpdateCrfVersionInput }
  >({
    mutationFn: ({ id, body }) => api.updateCrfVersion(id, body),
    onSuccess: () => {
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.versionsByProject(projectCode),
      });
    },
  });
}

/**
 * Make a CRF version the one in force — or stop it being the one in
 * force.
 *
 * The flag has one write path on the server: activating a version
 * deactivates the project's other active version, so the project never
 * has two — and clearing it leaves the project with no active version
 * at all.
 */
export function useSetCrfVersionActive(projectCode: string) {
  const qc = useQueryClient();
  return useMutation<
    CrfVersion,
    ApiError,
    { id: number; body: SetCrfVersionActiveInput }
  >({
    mutationFn: ({ id, body }) => api.setCrfVersionActive(id, body),
    onSuccess: () => {
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.versionsByProject(projectCode),
      });
    },
  });
}

/**
 * Delete a CRF version.
 *
 * A hard delete: the version's forms go with it, and through them the
 * items, options, units and annotations. The confirmation is where
 * that consequence is made visible.
 */
export function useDeleteCrfVersion(projectCode: string) {
  const qc = useQueryClient();
  return useMutation<void, ApiError, { id: number }>({
    mutationFn: ({ id }) => api.deleteCrfVersion(id),
    onSuccess: () => {
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.versionsByProject(projectCode),
      });
    },
  });
}
