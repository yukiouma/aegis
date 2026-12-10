import { useMemo, useState } from "react";
import { useNavigate, useSearch } from "@tanstack/react-router";
import { Box, Typography } from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import {
  CrfFormSearchField,
  CrfReferenceFormTable,
  RemoveCrfReferenceFormDialog,
} from "../../components";
import {
  crfFormMatchesFragment,
  useCrfVersionLocations,
  useListCrfReferenceForms,
  useSetCrfFormReference,
} from "../../data/crf";
import { useCurrentUser } from "../../../auth";
import { useDebouncedValue } from "../../../../shared/hooks/useDebouncedValue";
import type { CrfForm } from "../../../../shared/api";

/**
 * The catalogue of CRF reference forms — every CRF form that is
 * reference material, across every project and every version.
 *
 * The project and the CRF version are shown beside each form because
 * two forms from different studies can share a code.
 */
export function CrfReferenceFormListPage() {
  const { t } = useI18n();
  const navigate = useNavigate();
  const routeSearch = useSearch({
    from: "/_authed/_layout/references/crf/",
  });
  const forms = useListCrfReferenceForms();
  const locations = useCrfVersionLocations();
  // Only a root or admin user may change a reference state, so the
  // controls that mark and unmark forms are offered only to them.
  const role = useCurrentUser().data?.role;
  const canManage = role === "root" || role === "admin";
  const setReference = useSetCrfFormReference();
  const [removing, setRemoving] = useState<CrfForm | null>(null);
  // The filter survives a trip through the read-only form, so it starts
  // from the keyword the address carries.
  const [fragment, setFragment] = useState(routeSearch.q ?? "");
  const debouncedFragment = useDebouncedValue(fragment, {
    delayMs: 300,
    maxWaitMs: 1000,
  });

  const rows = useMemo(
    () =>
      (forms.data ?? [])
        .filter((form) => crfFormMatchesFragment(form, debouncedFragment))
        .map((form) => {
          const location = locations.get(form.versionId);
          return {
            form,
            projectCode: location?.projectCode ?? null,
            versionName: location?.versionName ?? null,
          };
        }),
    [forms.data, locations, debouncedFragment],
  );

  return (
    <Box sx={{ p: 4, display: "flex", flexDirection: "column", gap: 3 }}>
      <Typography variant="h4">{t("reference.crf.heading")}</Typography>
      <CrfFormSearchField value={fragment} onChange={setFragment} />
      <CrfReferenceFormTable
        rows={rows}
        loading={forms.isLoading}
        error={forms.error}
        onRetry={() => void forms.refetch()}
        onOpenDetail={(form) =>
          navigate({
            to: "/references/crf/$formId",
            params: { formId: String(form.id) },
            // Carry the keyword, so the form's back control returns to
            // the catalogue with the filter still applied.
            search: { q: fragment || undefined },
          })
        }
        canManage={canManage}
        onAdd={() => navigate({ to: "/references/crf/add" })}
        onRemove={(form) => setRemoving(form)}
      />

      <RemoveCrfReferenceFormDialog
        open={removing != null}
        row={removing}
        onClose={() => setRemoving(null)}
        onConfirm={(form) =>
          setReference.mutate(
            { id: form.id, reference: false },
            { onSuccess: () => setRemoving(null) },
          )
        }
        mutationError={setReference.error}
        mutationPending={setReference.isPending}
      />
    </Box>
  );
}
