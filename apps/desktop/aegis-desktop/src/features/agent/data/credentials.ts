import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  api,
  type ApiError,
  type CreateCredentialInput,
  type CredentialView,
  type UpdateCredentialBody,
} from "../../../shared/api";
import { queryKeys } from "../../../shared/query";

export function useListCredentials() {
  return useQuery<CredentialView[], ApiError>({
    queryKey: queryKeys.agent.credentials(),
    queryFn: () => api.listAgentCredentials(),
  });
}

/**
 * Single credential by id. Manual-trigger like `useProject`: the edit
 * drawer drives the read with `refetch()`, so the API key the list
 * withholds is fetched once, when the drawer opens. `staleTime: 0`
 * keeps the read fresh.
 */
export function useCredential(id: string | null) {
  return useQuery<CredentialView, ApiError>({
    queryKey:
      id === null
        ? ["agent", "credential", "__disabled__"]
        : queryKeys.agent.credential(id),
    queryFn: () => {
      if (id === null) throw new Error("useCredential disabled");
      return api.getAgentCredential(id);
    },
    enabled: false,
    staleTime: 0,
  });
}

export function useCreateCredential() {
  const qc = useQueryClient();
  return useMutation<CredentialView, ApiError, CreateCredentialInput>({
    mutationFn: (input) => api.createAgentCredential(input),
    onSuccess: () =>
      qc.invalidateQueries({ queryKey: queryKeys.agent.credentials() }),
  });
}

export function useUpdateCredential() {
  const qc = useQueryClient();
  return useMutation<
    CredentialView,
    ApiError,
    { id: string; body: UpdateCredentialBody }
  >({
    mutationFn: ({ id, body }) => api.updateAgentCredential(id, body),
    onSuccess: (_data, vars) => {
      qc.invalidateQueries({ queryKey: queryKeys.agent.credentials() });
      qc.invalidateQueries({ queryKey: queryKeys.agent.credential(vars.id) });
    },
  });
}

export function useDeleteCredential() {
  const qc = useQueryClient();
  return useMutation<void, ApiError, string>({
    mutationFn: (id) => api.deleteAgentCredential(id),
    onSuccess: (_data, id) => {
      qc.invalidateQueries({ queryKey: queryKeys.agent.credentials() });
      // The single-credential entry, and the API key it holds, are gone
      // with the row.
      qc.removeQueries({ queryKey: queryKeys.agent.credential(id) });
    },
  });
}

export function useActivateCredential() {
  const qc = useQueryClient();
  return useMutation<CredentialView, ApiError, string>({
    mutationFn: (id) => api.activateAgentCredential(id),
    onSuccess: () =>
      qc.invalidateQueries({ queryKey: queryKeys.agent.credentials() }),
  });
}

export function useDeactivateCredential() {
  const qc = useQueryClient();
  return useMutation<CredentialView, ApiError, string>({
    mutationFn: (id) => api.deactivateAgentCredential(id),
    onSuccess: () =>
      qc.invalidateQueries({ queryKey: queryKeys.agent.credentials() }),
  });
}
