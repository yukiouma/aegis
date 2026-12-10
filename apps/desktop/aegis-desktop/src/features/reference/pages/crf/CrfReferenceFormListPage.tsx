import { useState } from "react";
import { useNavigate } from "@tanstack/react-router";
import { Box, Typography } from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import {
  CrfReferenceFormTable,
  RemoveCrfReferenceFormDialog,
} from "../../components";
import {
  useCrfVersionLocations,
  useListCrfReferenceForms,
  useSetCrfFormReference,
} from "../../data/crf";
import { useCurrentUser } from "../../../auth";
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
  const forms = useListCrfReferenceForms();
  const locations = useCrfVersionLocations();
  // Only a root or admin user may change a reference state, so the
  // control that marks forms is offered only to them.
  const role = useCurrentUser().data?.role;
  const canAdd = role === "root" || role === "admin";
  const setReference = useSetCrfFormReference();
  const [removing, setRemoving] = useState<CrfForm | null>(null);

  const rows = (forms.data ?? []).map((form) => {
    const location = locations.get(form.versionId);
    return {
      form,
      projectCode: location?.projectCode ?? null,
      versionName: location?.versionName ?? null,
    };
  });

  return (
    <Box sx={{ p: 4, display: "flex", flexDirection: "column", gap: 3 }}>
      <Typography variant="h4">{t("reference.crf.heading")}</Typography>
      <CrfReferenceFormTable
        rows={rows}
        loading={forms.isLoading}
        error={forms.error}
        onRetry={() => void forms.refetch()}
        onOpenDetail={(form) =>
          navigate({
            to: "/references/crf/$formId",
            params: { formId: String(form.id) },
          })
        }
        canAdd={canAdd}
        onAdd={() => navigate({ to: "/references/crf/add" })}
        canRemove={canAdd}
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
