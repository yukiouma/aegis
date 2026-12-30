import { useCallback, useMemo, useState } from "react";
import {
  Alert,
  Box,
  Chip,
  CircularProgress,
  IconButton,
  Tooltip,
} from "@aegis/ui/mui";
import { SmartToy as SmartToyIcon } from "@aegis/ui/icons";
import { useI18n } from "@aegis/ui/i18n";
import { useNavigate, useParams } from "@tanstack/react-router";

import { PageBackButton } from "../../agent";
import { useProjectMembers } from "../../project-list";
import { useUserNameMap } from "../../user";
import type { MissionViewResponse } from "../../../shared/api";
import { errorMessage } from "../../../shared/api/error";
import { useDebouncedValue } from "../../../shared/hooks/useDebouncedValue";

import { MissionAssignmentTable } from "../components/MissionAssignmentTable";
import { MissionAssignDrawer } from "../components/MissionAssignDrawer";
import { MissionFilterDrawer } from "../components/MissionFilterDrawer";
import { AutoMissionAssignmentDrawer } from "../components/AutoMissionAssignmentDrawer";
import { CreateMissionDialog } from "../components/CreateMissionDialog";
import { DeleteMissionDialog } from "../components/DeleteMissionDialog";
import {
  missionKindOf,
  useCreateMission,
  useDeleteMission,
  useListMissionsByProject,
} from "../data/missions";
import { useIsProjectLeader } from "../data/leader";

/**
 * The mission assignment page: a project's missions of one kind, and
 * who is on them.
 *
 * The page is about one kind at a time, and the kind is part of the
 * address: the page is at `/project/<code>/missions/<kind>`. Every
 * member of the project may read it; what they may change is another
 * matter.
 *
 * The header carries the back control, the title and the kind. The
 * filters — the search, and the people on the project — live in a
 * drawer the table opens, so that the page itself carries the missions
 * and not the controls that narrow them.
 */
export function MissionAssignmentPage() {
  const { projectCode, missionKind } = useParams({ strict: false }) as {
    projectCode: string;
    missionKind: string;
  };
  const navigate = useNavigate();
  const { t } = useI18n();

  const kind = missionKindOf(missionKind);

  const missionsQuery = useListMissionsByProject(projectCode, kind ?? "crf");
  const missions = missionsQuery.data ?? [];

  // The project itself — its members are the people the filter offers.
  const members = useProjectMembers(projectCode, { enabled: true });

  const resolveName = useUserNameMap();

  // The editing controls belong to a leader of the project alone. The
  // server is the authority on that; this governs the affordance.
  const isLeader = useIsProjectLeader(projectCode);
  const canManage = isLeader === true;

  const createMission = useCreateMission(projectCode, kind ?? "crf");
  const deleteMission = useDeleteMission(projectCode, kind ?? "crf");

  const [search, setSearch] = useState("");
  const [assignees, setAssignees] = useState<string[]>([]);
  const [filterOpen, setFilterOpen] = useState(false);
  const [assignFor, setAssignFor] = useState<string | null>(null);
  const [createOpen, setCreateOpen] = useState(false);
  const [deleteFor, setDeleteFor] = useState<MissionViewResponse | null>(null);
  const [autoOpen, setAutoOpen] = useState(false);

  // The search settles before it filters, so that typing narrows the
  // list once the typing pauses rather than on every keystroke.
  const settledSearch = useDebouncedValue(search, {
    delayMs: 300,
    maxWaitMs: 1000,
  });

  /**
   * The missions the page shows.
   *
   * The server lists them in the order it holds them; the page shows
   * them in mission-code order, because the code is how a mission is
   * named and how it is asked for.
   *
   * The search matches a mission's code or its description, so one box
   * finds a mission by its name or by what it is for. A mission with no
   * description cannot match on that, and is found by its code alone.
   */
  const filtered = useMemo(() => {
    const sorted = [...missions].sort((a, b) =>
      a.missionCode.localeCompare(b.missionCode),
    );
    const wanted = settledSearch.trim().toLowerCase();
    if (wanted === "" && assignees.length === 0) return sorted;

    return sorted.filter((mission) => {
      if (wanted !== "") {
        const code = mission.missionCode.toLowerCase();
        const description = (mission.missionDescription ?? "").toLowerCase();
        if (!code.includes(wanted) && !description.includes(wanted)) {
          return false;
        }
      }
      if (
        assignees.length > 0 &&
        !mission.assignees.some((assignee) =>
          assignees.includes(assignee.userCode),
        )
      ) {
        return false;
      }
      return true;
    });
  }, [missions, settledSearch, assignees]);

  /**
   * Where the back control goes.
   *
   * The kind is enough to name the place the reader came from: the CRF
   * kind from the CRF form list, the SDTM specification kind from the
   * project SDTM domain list — that is where those missions are made.
   * The kinds that have no list page of their own go back to the
   * workspace's dashboard.
   */
  const goBack = useCallback(() => {
    if (kind === "crf") {
      navigate({ to: "/project/$projectCode/crf", params: { projectCode } });
      return;
    }
    if (kind === "sdtm_spec") {
      navigate({ to: "/project/$projectCode/sdtm", params: { projectCode } });
      return;
    }
    navigate({
      to: "/project/$projectCode/dashboard",
      params: { projectCode },
    });
  }, [kind, navigate, projectCode]);

  if (kind === null) {
    return (
      <Box sx={{ p: 4 }}>
        <Alert severity="error">
          {t("missionAssignment.kind.unknown", { name: missionKind })}
        </Alert>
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
        <PageBackButton onBack={goBack} />
        <Box sx={{ fontSize: 20, fontWeight: 500 }}>
          {t("missionAssignment.title")}
        </Box>
        <Chip size="small" label={t(`missionAssignment.kind.${kind}`)} />
        <Box sx={{ flexGrow: 1 }} />
        {canManage && (
          <Tooltip title={t("missionAssignment.action.auto")}>
            <IconButton
              size="small"
              aria-label={t("missionAssignment.action.auto")}
              onClick={() => setAutoOpen(true)}
            >
              <SmartToyIcon />
            </IconButton>
          </Tooltip>
        )}
      </Box>

      {missionsQuery.isError && (
        <Alert severity="error">
          {t("missionAssignment.list.loadFailed", {
            message: errorMessage(missionsQuery.error),
          })}
        </Alert>
      )}
      {missionsQuery.isFetching && !missionsQuery.data && (
        <Box sx={{ display: "flex", justifyContent: "center", py: 4 }}>
          <CircularProgress />
        </Box>
      )}
      {missions.length === 0 && !missionsQuery.isError && (
        <Alert severity="info">{t("missionAssignment.list.empty")}</Alert>
      )}
      {missions.length > 0 && filtered.length === 0 && (
        <Alert severity="info">{t("missionAssignment.list.noMatch")}</Alert>
      )}

      <MissionAssignmentTable
        missions={filtered}
        resolveName={resolveName}
        canManage={canManage}
        onCreate={() => setCreateOpen(true)}
        onFilter={() => setFilterOpen(true)}
        onAssign={(mission) => setAssignFor(mission.missionCode)}
        onDelete={(mission) => setDeleteFor(mission)}
      />

      <MissionFilterDrawer
        open={filterOpen}
        search={search}
        onSearchChange={setSearch}
        members={members}
        assignees={assignees}
        onAssigneesChange={setAssignees}
        onClear={() => {
          setSearch("");
          setAssignees([]);
        }}
        onClose={() => setFilterOpen(false)}
      />

      <MissionAssignDrawer
        open={assignFor !== null}
        projectCode={projectCode}
        kind={kind}
        canMutate={canManage}
        missionCode={assignFor}
        missions={missions}
        onClose={() => setAssignFor(null)}
      />

      <AutoMissionAssignmentDrawer
        open={autoOpen}
        projectCode={projectCode}
        kind={kind}
        canMutate={canManage}
        onClose={() => {
          setAutoOpen(false);
          // The agent may have staffed the missions while the drawer
          // was open, so the list is read again — the page stays where
          // it is, and shows what the agent did.
          void missionsQuery.refetch();
        }}
      />

      <CreateMissionDialog
        open={createOpen}
        canMutate={canManage}
        onClose={() => setCreateOpen(false)}
        onCreate={(missionCode, missionDescription) => {
          createMission.mutate(
            {
              projectCode,
              missionKind: kind,
              missionCode,
              missionDescription,
              assignees: [],
            },
            { onSuccess: () => setCreateOpen(false) },
          );
        }}
        mutationError={createMission.error}
        mutationPending={createMission.isPending}
      />

      <DeleteMissionDialog
        open={deleteFor !== null}
        canMutate={canManage}
        missionCode={deleteFor?.missionCode ?? null}
        onClose={() => setDeleteFor(null)}
        onConfirm={() => {
          if (deleteFor === null) return;
          deleteMission.mutate(deleteFor.id, {
            onSuccess: () => setDeleteFor(null),
          });
        }}
        mutationError={deleteMission.error}
        mutationPending={deleteMission.isPending}
      />
    </Box>
  );
}
