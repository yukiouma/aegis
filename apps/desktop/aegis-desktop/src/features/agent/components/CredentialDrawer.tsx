import { useEffect, useRef, useState } from "react";
import {
  Alert,
  Box,
  Button,
  Checkbox,
  Drawer,
  FormControlLabel,
  IconButton,
  InputAdornment,
  Stack,
  TextField,
  Typography,
} from "@aegis/ui/mui";
import {
  Visibility as VisibilityIcon,
  VisibilityOff as VisibilityOffIcon,
} from "@aegis/ui/icons";
import { useI18n } from "@aegis/ui/i18n";

import { errorMessage } from "../../../shared/api/error";
import type {
  ApiError,
  CreateCredentialInput,
  CredentialView,
  UpdateCredentialBody,
} from "../../../shared/api";
import { useCredential } from "../data";
import { maskApiKey } from "../mask";

export interface CredentialDrawerProps {
  open: boolean;
  mode: "create" | "edit";
  /** The credential being edited. Required in edit mode. */
  row?: CredentialView;
  /** Whether the application already has an active credential. */
  hasActiveCredential: boolean;
  onClose: () => void;
  onCreate: (input: CreateCredentialInput, useNow: boolean) => void;
  onUpdate: (body: UpdateCredentialBody) => void;
  mutationError: ApiError | null;
  mutationPending: boolean;
}

/**
 * The context window as the wire wants it: `null` when the field is
 * empty, the number when it holds a positive whole number, and
 * `undefined` when it holds anything else.
 */
function parseContextWindow(raw: string): number | null | undefined {
  const trimmed = raw.trim();
  if (trimmed === "") return null;
  if (!/^\d+$/.test(trimmed)) return undefined;
  const value = Number(trimmed);
  return Number.isSafeInteger(value) && value > 0 ? value : undefined;
}

export function CredentialDrawer({
  open,
  mode,
  row,
  hasActiveCredential,
  onClose,
  onCreate,
  onUpdate,
  mutationError,
  mutationPending,
}: CredentialDrawerProps) {
  const { t } = useI18n();

  const [name, setName] = useState("");
  const [endpoint, setEndpoint] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [model, setModel] = useState("");
  const [contextWindow, setContextWindow] = useState("");
  // A credential is never active when it is created, so the box starts
  // ticked only when there is nothing in use to replace.
  const [useNow, setUseNow] = useState(!hasActiveCredential);
  const [revealed, setRevealed] = useState(false);

  // The list never carries the API key, so edit mode reads the single
  // credential once to show it masked.
  const fetched = useCredential(mode === "edit" && row ? row.id : null);

  useEffect(() => {
    if (!open) return;
    setRevealed(false);
    if (mode === "create") {
      setName("");
      setEndpoint("");
      setApiKey("");
      setModel("");
      setContextWindow("");
      setUseNow(!hasActiveCredential);
      return;
    }
    if (!row) return;
    setName(row.name);
    setEndpoint(row.baseUrl);
    setModel(row.modelId);
    setContextWindow(row.contextWindow == null ? "" : String(row.contextWindow));
  }, [open, mode, row, hasActiveCredential]);

  // The ref keeps StrictMode's double-invoked effect from firing the
  // read twice for the same credential.
  const lookedUpId = useRef<string | null>(null);
  useEffect(() => {
    if (mode !== "edit" || !row) return;
    if (lookedUpId.current === row.id) return;
    lookedUpId.current = row.id;
    void fetched.refetch();
  }, [mode, row, fetched]);

  const storedKey = fetched.data?.apiKey ?? "";

  const parsedContextWindow = parseContextWindow(contextWindow);
  const contextWindowInvalid = parsedContextWindow === undefined;

  const submitDisabled =
    mutationPending ||
    contextWindowInvalid ||
    name.trim() === "" ||
    model.trim() === "" ||
    (mode === "create" && (endpoint.trim() === "" || apiKey.trim() === ""));

  function handleSubmit() {
    if (submitDisabled || parsedContextWindow === undefined) return;
    if (mode === "edit") {
      // The endpoint and the API key are fixed at creation, so the
      // update never carries them.
      onUpdate({
        name: name.trim(),
        modelId: model.trim(),
        contextWindow: parsedContextWindow,
      });
      return;
    }
    onCreate(
      {
        name: name.trim(),
        baseUrl: endpoint.trim(),
        apiKey: apiKey.trim(),
        modelId: model.trim(),
        contextWindow: parsedContextWindow,
      },
      useNow,
    );
  }

  return (
    <Drawer
      anchor="right"
      open={open}
      onClose={onClose}
      slotProps={{ paper: { sx: { width: 480 } } }}
    >
      <Box sx={{ p: 3, display: "flex", flexDirection: "column", gap: 2 }}>
        <Typography variant="h6">
          {t(
            mode === "create"
              ? "agent.credential.create.title"
              : "agent.credential.edit.title",
          )}
        </Typography>

        <TextField
          size="small"
          label={t("agent.credential.field.name")}
          value={name}
          onChange={(e) => setName(e.target.value)}
          required
        />
        <TextField
          size="small"
          label={t("agent.credential.field.endpoint")}
          value={endpoint}
          onChange={(e) => setEndpoint(e.target.value)}
          disabled={mode === "edit"}
          required
        />
        {mode === "create" ? (
          <TextField
            size="small"
            label={t("agent.credential.field.apiKey")}
            value={apiKey}
            onChange={(e) => setApiKey(e.target.value)}
            required
          />
        ) : (
          <TextField
            size="small"
            type="text"
            label={t("agent.credential.field.apiKey")}
            value={revealed ? storedKey : maskApiKey(storedKey)}
            disabled
            slotProps={{
              input: {
                endAdornment: (
                  <InputAdornment position="end">
                    <IconButton
                      size="small"
                      aria-label={t(
                        revealed
                          ? "agent.credential.apiKey.hide"
                          : "agent.credential.apiKey.show",
                      )}
                      onClick={() => setRevealed((r) => !r)}
                    >
                      {revealed ? (
                        <VisibilityOffIcon fontSize="small" />
                      ) : (
                        <VisibilityIcon fontSize="small" />
                      )}
                    </IconButton>
                  </InputAdornment>
                ),
              },
            }}
          />
        )}
        <TextField
          size="small"
          label={t("agent.credential.field.model")}
          value={model}
          onChange={(e) => setModel(e.target.value)}
          required
        />
        <TextField
          size="small"
          label={t("agent.credential.field.contextWindow")}
          value={contextWindow}
          onChange={(e) => setContextWindow(e.target.value)}
          slotProps={{ htmlInput: { inputMode: "numeric" } }}
          error={contextWindowInvalid}
          helperText={
            contextWindowInvalid
              ? t("agent.credential.validation.contextWindow")
              : undefined
          }
        />

        {mode === "create" ? (
          <FormControlLabel
            control={
              <Checkbox
                checked={useNow}
                onChange={(e) => setUseNow(e.target.checked)}
              />
            }
            label={t("agent.credential.field.useNow")}
          />
        ) : (
          <Typography variant="body2" color="text.secondary">
            {t("agent.credential.locked")}
          </Typography>
        )}

        {mutationError && (
          <Alert severity="error">
            {t("agent.credential.saveFailed", {
              message: errorMessage(mutationError),
            })}
          </Alert>
        )}

        <Stack direction="row" spacing={1} sx={{ justifyContent: "flex-end" }}>
          <Button onClick={onClose} disabled={mutationPending}>
            {t("common.cancel")}
          </Button>
          <Button
            variant="contained"
            onClick={handleSubmit}
            disabled={submitDisabled}
          >
            {t(mode === "create" ? "common.create" : "common.save")}
          </Button>
        </Stack>
      </Box>
    </Drawer>
  );
}
