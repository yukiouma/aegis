import { useEffect, useState } from "react";
import { useNavigate, useParams } from "@tanstack/react-router";

import {
  Alert,
  Box,
  Button,
  CircularProgress,
  FormControlLabel,
  IconButton,
  MenuItem,
  Snackbar,
  Switch,
  TextField,
  Tooltip,
  Typography,
} from "@aegis/ui/mui";
import { ArrowBack as ArrowBackIcon } from "@aegis/ui/icons";
import { useI18n } from "@aegis/ui/i18n";

import { errorMessage } from "../../../shared/api/error";
import type { ApiError, CrfEdcType } from "../../../shared/api";
import { queryKeys, queryClient } from "../../../shared/query";
import { useDebouncedValue } from "../../../shared/hooks/useDebouncedValue";
import { useListCrfVersions } from "../data/versions";
import { useImportAls } from "../data/import";
import { AlsDropZone } from "../components/AlsDropZone";

/**
 * Create a new CRF version under a project by uploading an ALS file.
 *
 * User enters a version name (with duplicate check against the
 * project's existing versions), selects an EDC source type
 * (RAVE / eCollect V6 / eCollect Legacy), picks an ALS file
 * (.xls / .xlsx / .xml), and says whether the version is to be the
 * one in force. Submit sends { name, projectCode, filepath, edcType,
 * active } to the Rust `import_als` command, which parses the ALS,
 * pre-validates against the same kind-shape rules the server
 * enforces on `bulk_create_form`, creates the version, issues one
 * bulk form-create per form, and — when asked — makes the version the
 * one in force once its forms are in. On success, navigates to the
 * version management page, where the new version is listed.
 */
export function CreateCrfVersionPage() {
  const navigate = useNavigate();
  const { t } = useI18n();

  const params = useParams({ strict: false }) as { projectCode?: string };
  const projectCode = params.projectCode ?? "";

  const [name, setName] = useState("");
  const [edcType, setEdcType] = useState<CrfEdcType | "">("");
  const [filepath, setFilepath] = useState<string | null>(null);
  // The switch is unset until the user chooses; until then it takes
  // the default. Once chosen, the choice stands.
  const [activeChoice, setActiveChoice] = useState<boolean | null>(null);

  const debouncedName = useDebouncedValue(name, {
    delayMs: 300,
    maxWaitMs: 1000,
  });
  const versionsQuery = useListCrfVersions(projectCode || null);
  const versions = versionsQuery.data;
  const versionsKnown = versions !== undefined;
  // The project may have no active CRF version, and then the version
  // being made is the one that should be active — so the switch starts
  // on. A project that already has one keeps it: creating a version
  // never quietly replaces the one in force.
  const hasActiveVersion = (versions ?? []).some((v) => v.active);
  const setActive = activeChoice ?? (versionsKnown ? !hasActiveVersion : false);
  // Duplicate detection uses the debounced name so we don't refetch
  // versions on every keystroke; submit-gating uses the live name so
  // the button enables as soon as the user types something.
  const trimmedLive = name.trim();
  const trimmedDebounced = debouncedName.trim();
  const duplicate =
    trimmedDebounced.length > 0 &&
    (versionsQuery.data ?? []).some((v) => v.name === trimmedDebounced);

  const importMutation = useImportAls();

  const canSubmit =
    trimmedLive.length > 0 &&
    !duplicate &&
    edcType !== "" &&
    filepath !== null &&
    !importMutation.isPending;

  function goBack() {
    navigate({
      to: "/project/$projectCode/crf/versions",
      params: { projectCode },
    });
  }

  // On success, invalidate the version list and the new version's
  // form list, then navigate to the form list with the new version
  // id pre-selected.
  useEffect(() => {
    if (!importMutation.data) return;
    const view = importMutation.data;
    queryClient.invalidateQueries({
      queryKey: queryKeys.crf.versionsByProject(projectCode),
    });
    queryClient.invalidateQueries({
      queryKey: queryKeys.crf.formsByVersion(view.id),
    });
    navigate({
      to: "/project/$projectCode/crf/versions",
      params: { projectCode },
      replace: true,
    });
    // fire once on success only
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [importMutation.data]);

  function submit() {
    if (!canSubmit || filepath === null) return;
    importMutation.mutate({
      name: trimmedLive,
      projectCode,
      filepath,
      edcType: edcType as CrfEdcType,
      active: setActive,
    });
  }

  const snackbarOpen = importMutation.isError || importMutation.isSuccess;

  return (
    <Box sx={{ p: 4, display: "flex", flexDirection: "column", gap: 3 }}>
      <Box sx={{ display: "flex", alignItems: "center", gap: 1 }}>
        <Tooltip title={t("common.back")}>
          <IconButton onClick={goBack} aria-label={t("common.back")}>
            <ArrowBackIcon />
          </IconButton>
        </Tooltip>
        <Typography variant="h5">{t("crf.import.title")}</Typography>
      </Box>

      {importMutation.isPending ? (
        <Box
          sx={{
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            gap: 2,
            py: 8,
          }}
        >
          <CircularProgress />
          <Typography>{t("crf.import.importing")}</Typography>
        </Box>
      ) : (
        <>
          <TextField
            label={t("crf.import.nameLabel")}
            placeholder={t("crf.import.namePlaceholder")}
            value={name}
            onChange={(e) => setName(e.target.value)}
            error={duplicate}
            helperText={
              duplicate
                ? t("crf.import.errors.nameDuplicate", { name: trimmedDebounced })
                : ""
            }
          />

          <TextField
            select
            label={t("crf.import.edcTypeLabel")}
            value={edcType}
            onChange={(e) =>
              setEdcType(e.target.value as CrfEdcType | "")
            }
            error={edcType === ""}
            helperText={
              edcType === "" ? t("crf.import.errors.edcTypeRequired") : ""
            }
          >
            <MenuItem value="rave">{t("crf.import.edcTypeRave")}</MenuItem>
            <MenuItem value="ecollectV6">
              {t("crf.import.edcTypeEcollectV6")}
            </MenuItem>
            <MenuItem value="ecollectLegacy">
              {t("crf.import.edcTypeEcollectLegacy")}
            </MenuItem>
          </TextField>

          <FormControlLabel
            control={
              <Switch
                checked={setActive}
                disabled={!versionsKnown}
                onChange={(e) => setActiveChoice(e.target.checked)}
              />
            }
            label={t("crf.import.setActive")}
          />

          <AlsDropZone
            filepath={filepath}
            onFilepathChange={setFilepath}
          />

          <Button
            variant="contained"
            disabled={!canSubmit}
            onClick={submit}
          >
            {t("crf.import.submit")}
          </Button>
        </>
      )}

      <Snackbar
        open={snackbarOpen}
        autoHideDuration={4000}
        onClose={() => {
          if (importMutation.isError) importMutation.reset();
        }}
      >
        <Alert severity={importMutation.isError ? "error" : "success"}>
          {importMutation.isError
            ? t("crf.import.failure", {
                message: errorMessage(importMutation.error as ApiError),
              })
            : t("crf.import.success", {
                name: importMutation.data?.name ?? "",
              })}
        </Alert>
      </Snackbar>
    </Box>
  );
}