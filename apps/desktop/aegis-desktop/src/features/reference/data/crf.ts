import { useMutation, useQueries, useQuery, useQueryClient } from "@tanstack/react-query";

import { api, type ApiError, type CrfForm } from "../../../shared/api";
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
 * Every CRF version, keyed by its id, together with the project it
 * belongs to.
 *
 * A form on the wire carries only its owning version's id, so the
 * project code and the version name have to be resolved from the
 * projects and their versions. A version's name is only unique within
 * its project, which is why both are carried.
 */
export function useCrfVersionLocations(): Map<number, CrfVersionLocation> {
  const projects = useListProjects();
  const versions = useQueries({
    queries: (projects.data ?? []).map((project) => ({
      queryKey: queryKeys.crf.versionsByProject(project.code),
      queryFn: () => api.listCrfVersions(project.code),
    })),
  });

  const locations = new Map<number, CrfVersionLocation>();
  (projects.data ?? []).forEach((project, index) => {
    for (const version of versions[index]?.data ?? []) {
      locations.set(version.id, {
        projectCode: project.code,
        versionName: version.name,
      });
    }
  });
  return locations;
}
