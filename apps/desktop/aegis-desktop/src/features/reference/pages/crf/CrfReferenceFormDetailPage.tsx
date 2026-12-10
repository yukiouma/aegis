import { useMemo } from "react";
import {
  Alert,
  Box,
  Chip,
  CircularProgress,
  IconButton,
  Stack,
  Typography,
} from "@aegis/ui/mui";
import { ArrowBack as ArrowBackIcon } from "@aegis/ui/icons";
import { useI18n } from "@aegis/ui/i18n";
import { useNavigate, useParams } from "@tanstack/react-router";

import {
  CrfAnnotationArea,
  CrfItemRow,
  annotationColor,
  sortByDomainAnnotationOrder,
  useCrfFormDetail,
  useGetCrfForm,
} from "../../../crf";
import { errorMessage } from "../../../../shared/api/error";
import { useCrfVersionLocations } from "../../data/crf";

/**
 * A CRF reference form, read-only.
 *
 * This is the project's form view without its editing: no
 * new-annotation menu, no annotation editing, no dialogs, no
 * not-submitted clearing, no issue affordances, no form approval
 * status and no CRF tools menu. Reference material is read here; it is
 * changed where it was authored, inside its project.
 */
export function CrfReferenceFormDetailPage() {
  const { t } = useI18n();
  const { formId } = useParams({ strict: false }) as { formId?: string };
  const navigate = useNavigate();
  const id =
    formId != null && Number.isFinite(Number(formId)) && Number(formId) > 0
      ? Number(formId)
      : null;

  const formQuery = useGetCrfForm(id);
  const detailQuery = useCrfFormDetail(id);
  const locations = useCrfVersionLocations();

  const form = formQuery.data;
  const detail = detailQuery.data;
  const location = id != null ? locations.get(form?.versionId ?? -1) : undefined;

  const colorByDomainAnnotationId = useMemo(() => {
    const map = new Map<number, number>();
    detail?.domainAnnotations.forEach((d, i) => map.set(d.id, i));
    return map;
  }, [detail]);

  // An annotation needs a domain annotation to belong to, so a form
  // with none has nothing to hang an annotation on.
  const noDomainAnnotations =
    (detail?.domainAnnotations.length ?? 0) === 0;

  const back = () => navigate({ to: "/references/crf" });

  if (id == null) {
    return (
      <Box sx={{ p: 4, display: "flex", flexDirection: "column", gap: 2 }}>
        <Box sx={{ display: "flex", alignItems: "center", gap: 2 }}>
          <IconButton aria-label={t("reference.crf.detail.back")} onClick={back}>
            <ArrowBackIcon />
          </IconButton>
          <Typography variant="h4">{t("reference.crf.detail.title")}</Typography>
        </Box>
        <Alert severity="error">{t("common.invalidId")}</Alert>
      </Box>
    );
  }

  return (
    <Box sx={{ p: 4, display: "flex", flexDirection: "column", gap: 2 }}>
      <Box
        sx={{
          display: "flex",
          flexDirection: "row",
          alignItems: "center",
          flexWrap: "wrap",
          gap: 2,
        }}
      >
        <IconButton aria-label={t("reference.crf.detail.back")} onClick={back}>
          <ArrowBackIcon />
        </IconButton>
        {form?.code && (
          <Chip
            sx={{ minWidth: 70 }}
            size="small"
            label={form.code}
            variant="outlined"
            data-testid="crf-reference-form-code"
          />
        )}
        <Typography
          variant="h5"
          data-testid="crf-reference-form-name"
        >
          {form?.name ?? t("reference.crf.detail.title")}
        </Typography>
        {/* Where the material came from — a reference form can belong
            to any project. */}
        <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap" }}>
          <Chip
            size="small"
            variant="outlined"
            label={location?.projectCode ?? ""}
            data-testid="crf-reference-form-project"
          />
          <Chip
            size="small"
            variant="outlined"
            label={location?.versionName ?? ""}
            data-testid="crf-reference-form-version"
          />
        </Stack>
        {/* The domain annotations, coloured by their position in the
            form's own list — the same order the project's form view
            colours them in. */}
        {detail && detail.domainAnnotations.length > 0 && (
          <Stack direction="row" spacing={1} sx={{ flexWrap: "wrap" }}>
            {detail.domainAnnotations.map((d, i) => (
              <Chip
                key={d.id}
                label={t("crf.detail.domainChip.label", {
                  name: d.name,
                  description: d.description,
                })}
                color={annotationColor(i)}
                size="small"
                variant="outlined"
                data-testid={`domain-annotation-chip-${d.id}`}
              />
            ))}
          </Stack>
        )}
      </Box>

      {formQuery.isFetching && !form && (
        <Box sx={{ display: "flex", justifyContent: "center", py: 4 }}>
          <CircularProgress />
        </Box>
      )}
      {formQuery.isError && (
        <Alert severity="error">{errorMessage(formQuery.error)}</Alert>
      )}
      {detailQuery.isError && (
        <Alert severity="error">
          {t("crf.detail.loadFailed", {
            message: errorMessage(detailQuery.error),
          })}
        </Alert>
      )}
      {detailQuery.isFetching && !detail && (
        <Box sx={{ display: "flex", justifyContent: "center", py: 4 }}>
          <CircularProgress />
        </Box>
      )}

      {/* Form-level annotation chips */}
      {detail && (
        <CrfAnnotationArea
          annotations={sortByDomainAnnotationOrder(
            detail.formAnnotations,
            colorByDomainAnnotationId,
          )}
          colorByDomainAnnotationId={colorByDomainAnnotationId}
          canEditAnnotations={false}
          onEdit={() => {}}
          onDelete={() => {}}
        />
      )}

      {/* Item list */}
      {detail && (
        <Box
          sx={{
            display: "flex",
            flexDirection: "column",
            gap: 1,
            maxHeight: "calc(100vh - 160px)",
            overflowY: "auto",
          }}
        >
          {detail.items.length === 0 ? (
            <Alert severity="info">{t("crf.detail.empty")}</Alert>
          ) : (
            detail.items.map((itemDetail) => (
              <CrfItemRow
                key={itemDetail.item.id}
                itemDetail={{
                  ...itemDetail,
                  annotations: sortByDomainAnnotationOrder(
                    itemDetail.annotations,
                    colorByDomainAnnotationId,
                  ),
                  options: itemDetail.options.map((opt) => ({
                    ...opt,
                    annotations: sortByDomainAnnotationOrder(
                      opt.annotations,
                      colorByDomainAnnotationId,
                    ),
                  })),
                  units: itemDetail.units.map((u) => ({
                    ...u,
                    annotations: sortByDomainAnnotationOrder(
                      u.annotations,
                      colorByDomainAnnotationId,
                    ),
                  })),
                }}
                colorByDomainAnnotationId={colorByDomainAnnotationId}
                canEditAnnotations={false}
                onCreateAnnotation={() => {}}
                onEditAnnotation={() => {}}
                onDeleteAnnotation={() => {}}
                onClearNotSubmitted={() => {}}
                formNotSubmitted={Boolean(form?.notSubmitted)}
                itemNotSubmitted={Boolean(itemDetail.item.notSubmitted)}
                noDomainAnnotations={noDomainAnnotations}
                openIssueCount={0}
                onOpenIssues={() => {}}
                missionExists={false}
                canOpenEmptyIssueDialog={false}
                canClearNotSubmitted={false}
              />
            ))
          )}
        </Box>
      )}
    </Box>
  );
}
