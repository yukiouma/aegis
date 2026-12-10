import { useMutation, useQueries, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  api,
  type ApiError,
  type CrfForm,
  type CrfVersion,
} from "../../../shared/api";
import { queryKeys } from "../../../shared/query/keys";
import { useListProjects } from "../../project-list";

/**
 * Every CRF form carrying the reference state — the reference material.
 *
 * The server's list spans every project and every version, so it is not
 * scoped to a project the way the other CRF lists are.
 */
export function useListCrfReferenceForms() {
  return useQuery<CrfForm[], ApiError>({
    queryKey: queryKeys.crf.referenceForms(),
    queryFn: () => api.listCrfReferenceForms(),
  });
}

/**
 * Set or unset a CRF form's reference state. Setting and unsetting
 * are the same call with a different value — nothing is created and
 * nothing is destroyed.
 */
export function useSetCrfFormReference() {
  const qc = useQueryClient();
  return useMutation<
    CrfForm,
    ApiError,
    { id: number; reference: boolean }
  >({
    mutationFn: ({ id, reference }) => api.setCrfFormReference(id, reference),
    onSuccess: (updated) => {
      void qc.invalidateQueries({
        queryKey: queryKeys.crf.referenceForms(),
      });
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
 * Where a CRF version lives — the project that owns it and the
 * version's own name.
 */
export interface CrfVersionLocation {
  projectCode: string;
  versionName: string;
}

/**
 * The CRF versions of each project, keyed by the project's code.
 *
 * Only the projects whose codes are passed are fetched. The tree
 * passes the projects whose node is expanded; the catalogue passes
 * every project, because a form on the wire carries only its owning
 * version's id.
 */
export function useCrfVersionsByProject(
  projectCodes: string[],
): Map<string, CrfVersion[]> {
  const queries = useQueries({
    queries: projectCodes.map((code) => ({
      queryKey: queryKeys.crf.versionsByProject(code),
      queryFn: () => api.listCrfVersions(code),
    })),
  });

  const byProject = new Map<string, CrfVersion[]>();
  projectCodes.forEach((code, index) => {
    const versions = queries[index]?.data;
    if (versions) byProject.set(code, versions);
  });
  return byProject;
}

/**
 * Every CRF version, keyed by its id, together with the project it
 * belongs to.
 *
 * A version's name is only unique within its project, which is why
 * both are carried.
 */
export function useCrfVersionLocations(): Map<number, CrfVersionLocation> {
  const projects = useListProjects();
  const byProject = useCrfVersionsByProject(
    (projects.data ?? []).map((project) => project.code),
  );

  const locations = new Map<number, CrfVersionLocation>();
  byProject.forEach((versions, projectCode) => {
    for (const version of versions) {
      locations.set(version.id, {
        projectCode,
        versionName: version.name,
      });
    }
  });
  return locations;
}
