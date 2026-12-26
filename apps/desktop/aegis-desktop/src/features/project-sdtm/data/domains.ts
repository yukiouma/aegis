import {
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";

import {
  api,
  type ApiError,
  type CreateProjectSdtmDomainInput,
  type ProjectSdtmDomainView,
} from "../../../shared/api";
import { queryKeys } from "../../../shared/query/keys";

import { useListProjectSdtmVersions } from "./versions";

/**
 * List the domains of one SDTM project version.
 *
 * The server returns them in `id ASC` (creation) order; the page
 * sorts by domain code for display.
 */
export function useListProjectSdtmDomains(versionId: number | null) {
  return useQuery<ProjectSdtmDomainView[], ApiError>({
    queryKey: queryKeys.projectSdtm.domainsByVersion(versionId ?? 0),
    queryFn: () => api.listProjectSdtmDomainsByVersion(versionId!),
    enabled: versionId != null && versionId > 0,
  });
}

/**
 * Create a domain inside a version.
 *
 * The created domain carries its own `sdtmProjectVersionId`, so the
 * success handler invalidates that version's domain list.
 */
export function useCreateProjectSdtmDomain() {
  const qc = useQueryClient();
  return useMutation<ProjectSdtmDomainView, ApiError, CreateProjectSdtmDomainInput>(
    {
      mutationFn: (input) => api.createProjectSdtmDomain(input),
      onSuccess: (created) => {
        void qc.invalidateQueries({
          queryKey: queryKeys.projectSdtm.domainsByVersion(
            created.sdtmProjectVersionId,
          ),
        });
      },
    },
  );
}

/**
 * The description a domain is read by.
 *
 * A domain carries one description per language. The project's language
 * wins; when the domain has no description in that language the first
 * available one is used, so the column is never blank for a domain that
 * has a description at all.
 */
export function pickDescription(
  domain: ProjectSdtmDomainView,
  language: string,
): string {
  const match = domain.descriptions.find((d) => d.lang === language);
  const chosen = match ?? domain.descriptions[0];
  return chosen?.details.description ?? "";
}

/**
 * The project's SDTM domains, across its versions, by their code and
 * their description.
 *
 * A mission is the project's, and it is named by a domain's code — so
 * the domains of every version of the project are needed, not only the
 * ones of the version the page is showing.
 *
 * A domain's description says what the domain is, and it becomes the
 * mission's description. The version the reader is looking at wins —
 * that is the one they can see. A domain that is only in older versions
 * takes the newest description it was given.
 */
export function useProjectSdtmDomainWorkByProject(
  projectCode: string | null,
  selectedVersionId: number | null,
  language: string,
) {
  const versionsQuery = useListProjectSdtmVersions(projectCode);
  const versions = versionsQuery.data ?? [];
  const queries = useQueries({
    queries: versions.map((version) => ({
      queryKey: queryKeys.projectSdtm.domainsByVersion(version.id),
      queryFn: () => api.listProjectSdtmDomainsByVersion(version.id),
    })),
  });

  // The versions arrive oldest first, so the last domain seen for a
  // code carries the newest description it was given.
  const descriptions = new Map<string, string>();
  for (const query of queries) {
    for (const domain of query.data ?? []) {
      descriptions.set(domain.domainCode, pickDescription(domain, language));
    }
  }

  // The version being looked at overrides it: that is the description
  // the reader can see.
  const viewed = versions.findIndex(
    (version) => version.id === selectedVersionId,
  );
  for (const domain of queries[viewed]?.data ?? []) {
    descriptions.set(domain.domainCode, pickDescription(domain, language));
  }

  return {
    /**
     * The project's domains, by their code and the description that
     * describes them.
     */
    work: [...descriptions].map(([code, description]) => ({
      code,
      description,
    })),
    /** Whether the domains are still being read. */
    loading:
      versionsQuery.isLoading ||
      queries.some((query) => query.isLoading),
  };
}

/**
 * Delete a domain.
 *
 * The delete endpoint answers `204 No Content`, so the response
 * carries no version id — the caller supplies it so the right domain
 * list can be invalidated.
 */
export function useDeleteProjectSdtmDomain() {
  const qc = useQueryClient();
  return useMutation<void, ApiError, { id: number; versionId: number }>({
    mutationFn: ({ id }) => api.deleteProjectSdtmDomain(id),
    onSuccess: (_void, vars) => {
      void qc.invalidateQueries({
        queryKey: queryKeys.projectSdtm.domainsByVersion(vars.versionId),
      });
    },
  });
}
