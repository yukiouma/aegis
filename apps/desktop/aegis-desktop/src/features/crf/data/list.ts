import {
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";

import {
  api,
  type ApiError,
  type CrfForm,
  type CrfVersion,
  type CreateCrfFormInput,
  type UpdateCrfFormInput,
} from "../../../shared/api";
import { queryKeys } from "../../../shared/query/keys";

export function useListCrfVersions(projectCode: string | null) {
  return useQuery<CrfVersion[], ApiError>({
    queryKey: queryKeys.crf.versionsByProject(projectCode ?? ""),
    queryFn: () => api.listCrfVersions(projectCode!),
    enabled: projectCode != null && projectCode !== "",
  });
}

export function useListCrfForms(versionId: number | null) {
  return useQuery<CrfForm[], ApiError>({
    queryKey: queryKeys.crf.formsByVersion(versionId ?? 0),
    queryFn: () => api.listCrfFormsByVersion(versionId!),
    enabled: versionId != null && versionId > 0,
  });
}

/**
 * One form, by its id — the header's fields: its code, its name,
 * whether it has been submitted, whether it is approved.
 *
 * Refetched on entry for the same reason as the form's detail: the
 * agent can mark a form as not submitted, and that mark reaches the
 * server without the desktop learning of it.
 */
export function useGetCrfForm(id: number | null) {
  return useQuery<CrfForm, ApiError>({
    queryKey: queryKeys.crf.form(id ?? 0),
    queryFn: () => api.getCrfFormById(id!),
    enabled: id != null && Number.isFinite(id) && id > 0,
    refetchOnMount: "always",
  });
}

export function useCreateCrfForm() {
  const qc = useQueryClient();
  return useMutation<
    CrfForm,
    ApiError,
    { versionId: number; body: CreateCrfFormInput }
  >({
    mutationFn: ({ versionId, body }) => api.createCrfForm(versionId, body),
    onSuccess: (created) => {
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.formsByVersion(created.versionId),
      });
    },
  });
}

export function useUpdateCrfForm() {
  const qc = useQueryClient();
  return useMutation<
    CrfForm,
    ApiError,
    { id: number; body: UpdateCrfFormInput }
  >({
    mutationFn: ({ id, body }) => api.updateCrfForm(id, body),
    onSuccess: (updated) => {
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.formsByVersion(updated.versionId),
      });
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.form(updated.id),
      });
    },
  });
}

export function useDeleteCrfForm() {
  const qc = useQueryClient();
  return useMutation<void, ApiError, { id: number; versionId: number }>({
    mutationFn: ({ id }) => api.deleteCrfForm(id),
    onSuccess: (_void, vars) => {
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.formsByVersion(vars.versionId),
      });
    },
  });
}

export function useSetCrfFormApproved() {
  const qc = useQueryClient();
  return useMutation<
    CrfForm,
    ApiError,
    { id: number; approved: boolean; missionId: number }
  >({
    mutationFn: ({ id, approved, missionId }) =>
      api.setCrfFormApproved(id, approved, missionId),
    onSuccess: (updated) => {
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.formsByVersion(updated.versionId),
      });
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.form(updated.id),
      });
    },
  });
}

/**
 * The CRF forms the project holds, across its versions, by their code
 * and their name.
 *
 * A mission is named by a form's code, and the mission belongs to the
 * project: the same code in two versions is one mission. So the forms of
 * every version are the forms the project's missions are named by.
 *
 * A form's name is what the mission is for, and it becomes the
 * mission's description. The name of the version the reader is looking
 * at wins — that is the name they are looking at. A form that is only
 * in older versions takes the newest name it was given.
 */
export function useCrfFormWorkByProject(
  projectCode: string | null,
  selectedVersionId: number | null,
) {
  const versionsQuery = useListCrfVersions(projectCode);
  const versions = versionsQuery.data ?? [];
  const queries = useQueries({
    queries: versions.map((version) => ({
      queryKey: queryKeys.crf.formsByVersion(version.id),
      queryFn: () => api.listCrfFormsByVersion(version.id),
    })),
  });

  // The versions arrive oldest first, so the last form seen for a code
  // carries the newest name it was given.
  const names = new Map<string, string>();
  for (const query of queries) {
    for (const form of query.data ?? []) {
      names.set(form.code, form.name);
    }
  }

  // The version being looked at overrides it: that is the name the
  // reader can see.
  const viewed = versions.findIndex(
    (version) => version.id === selectedVersionId,
  );
  for (const form of queries[viewed]?.data ?? []) {
    names.set(form.code, form.name);
  }

  return {
    /** The project's forms, by their code and the name that names them. */
    work: [...names].map(([code, description]) => ({ code, description })),
    /** Whether the forms are still being read. */
    loading:
      versionsQuery.isLoading ||
      queries.some((query) => query.isLoading),
  };
}
