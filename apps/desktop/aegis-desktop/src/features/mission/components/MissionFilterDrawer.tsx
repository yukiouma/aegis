import {
  Autocomplete,
  Box,
  Button,
  Drawer,
  TextField,
  Typography,
} from "@aegis/ui/mui";
import { useI18n } from "@aegis/ui/i18n";

import type { UserSummary } from "../../../shared/api";

export interface MissionFilterDrawerProps {
  /** Whether the drawer is open. */
  open: boolean;
  /** The text the list is narrowed by. */
  search: string;
  onSearchChange: (value: string) => void;
  /** The people the assignee filter offers. */
  members: UserSummary[];
  /** The codes of the people the list is narrowed to. */
  assignees: string[];
  onAssigneesChange: (value: string[]) => void;
  /** Both filters go back to nothing. */
  onClear: () => void;
  /** The drawer is dismissed. */
  onClose: () => void;
}

/**
 * Right-anchored filter drawer for the mission list.
 *
 * The search matches a mission's code or its description, so one box
 * finds a mission by its name or by what it is for. The assignee filter
 * keeps the missions a chosen person is on.
 *
 * Every filter takes effect as it is set, so the drawer does not ask the
 * user to confirm anything. Its only job is to be dismissed, and `onClose`
 * is what dismisses it — the filters stay applied when it goes, because a
 * drawer that is dismissed to get at the list is not a drawer that has
 * abandoned the filter.
 */
export function MissionFilterDrawer({
  open,
  search,
  onSearchChange,
  members,
  assignees,
  onAssigneesChange,
  onClear,
  onClose,
}: MissionFilterDrawerProps) {
  const { t } = useI18n();

  return (
    <Drawer
      anchor="right"
      open={open}
      onClose={onClose}
      slotProps={{ paper: { sx: { width: 480 } } }}
    >
      <Box sx={{ p: 3, display: "flex", flexDirection: "column", gap: 2 }}>
        <Typography variant="h6">{t("missionAssignment.filter.title")}</Typography>
        <TextField
          size="small"
          label={t("missionAssignment.filter.search")}
          value={search}
          onChange={(event) => onSearchChange(event.target.value)}
        />
        <Autocomplete
          multiple
          size="small"
          options={members}
          getOptionLabel={(member) => member.name}
          value={members.filter((member) => assignees.includes(member.code))}
          onChange={(_event, chosen) =>
            onAssigneesChange(chosen.map((member) => member.code))
          }
          isOptionEqualToValue={(option, value) => option.code === value.code}
          renderInput={(params) => (
            <TextField
              {...params}
              label={t("missionAssignment.filter.assignee")}
            />
          )}
        />
        <Box sx={{ display: "flex", gap: 1, justifyContent: "flex-end" }}>
          <Button onClick={onClear}>{t("common.clear")}</Button>
          <Button variant="contained" onClick={onClose}>
            {t("common.close")}
          </Button>
        </Box>
      </Box>
    </Drawer>
  );
}
