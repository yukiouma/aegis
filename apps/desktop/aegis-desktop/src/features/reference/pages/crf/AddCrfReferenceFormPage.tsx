import { useState } from "react";
import { useNavigate } from "@tanstack/react-router";
import {
  Alert,
  Box,
  IconButton,
  Paper,
  Skeleton,
  Switch,
  Table,
  TableBody,
  TableCell,
  TableContainer,
  TableHead,
  TableRow,
  Tooltip,
  Typography,
} from "@aegis/ui/mui";
import { ArrowBack as ArrowBackIcon, Launch as LaunchIcon } from "@aegis/ui/icons";
import { SimpleTreeView, TreeItem } from "@aegis/ui/tree-view";
import { useI18n } from "@aegis/ui/i18n";

import { useListCrfForms } from "../../../crf";
import { useListProjects } from "../../../project-list";
import {
  useCrfVersionsByProject,
  useSetCrfFormReference,
} from "../../data/crf";

/**
 * The tree's item ids. A project and a version are different kinds of
 * node, so their ids carry their kind.
 */
const PROJECT_PREFIX = "project:";
const VERSION_PREFIX = "version:";

const projectItemId = (code: string) => `${PROJECT_PREFIX}${code}`;
const versionItemId = (id: number) => `${VERSION_PREFIX}${id}`;

/**
 * Mark existing CRF forms as reference material.
 *
 * A tree on the left lists every project; expanding one fetches its
 * CRF versions and appends them as its children. Selecting a version
 * lists that version's forms on the right, each with a switch showing
 * whether the form is reference material. Nothing is created and
 * nothing is destroyed — the form and everything it owns are
 * untouched.
 */
export function AddCrfReferenceFormPage() {
  const { t } = useI18n();
  const navigate = useNavigate();
  const [expanded, setExpanded] = useState<string[]>([]);
  const [selectedVersionId, setSelectedVersionId] = useState<number | null>(
    null,
  );

  const projects = useListProjects();
  const projectList = projects.data ?? [];

  // Only the projects whose node is expanded are fetched — the tree
  // does not know a project's versions until its node is opened.
  const expandedCodes = expanded
    .filter((id) => id.startsWith(PROJECT_PREFIX))
    .map((id) => id.slice(PROJECT_PREFIX.length));
  const versionsByProject = useCrfVersionsByProject(expandedCodes);

  const forms = useListCrfForms(selectedVersionId);
  const setReference = useSetCrfFormReference();

  const handleItemClick = (itemId: string) => {
    // A project's node only opens and closes its versions — the form
    // list belongs to a version, so it changes only when a version is
    // chosen.
    if (!itemId.startsWith(VERSION_PREFIX)) return;
    setSelectedVersionId(Number(itemId.slice(VERSION_PREFIX.length)));
  };

  const back = () => navigate({ to: "/references/crf" });

  return (
    <Box sx={{ p: 4, display: "flex", flexDirection: "column", gap: 3 }}>
      <Box sx={{ display: "flex", alignItems: "center", gap: 2 }}>
        <IconButton aria-label={t("reference.crf.add.back")} onClick={back}>
          <ArrowBackIcon />
        </IconButton>
        <Typography variant="h4">{t("reference.crf.add.heading")}</Typography>
      </Box>

      <Box sx={{ display: "flex", gap: 3, alignItems: "flex-start" }}>
        <Paper
          sx={{
            p: 1,
            minWidth: 240,
            maxHeight: "calc(100vh - 220px)",
            overflow: "auto",
          }}
        >
          <SimpleTreeView
            expandedItems={expanded}
            onExpandedItemsChange={(_event, itemIds) =>
              setExpanded([...itemIds])
            }
            onItemClick={(_event, itemId) => handleItemClick(itemId)}
          >
            {projectList.map((project) => {
              const versions = versionsByProject.get(project.code) ?? [];
              // MUI treats an item with no children as not expandable,
              // so a project that has not loaded its versions yet keeps
              // a placeholder child: the tree renders an item's
              // children only once it is expanded, so the placeholder
              // stays invisible until then.
              const loaded = versionsByProject.has(project.code);
              return (
                <TreeItem
                  key={project.code}
                  itemId={projectItemId(project.code)}
                  label={project.code}
                >
                  {versions.length > 0 ? (
                    versions.map((version) => (
                      <TreeItem
                        key={version.id}
                        itemId={versionItemId(version.id)}
                        label={version.name}
                      />
                    ))
                  ) : loaded ? null : (
                    <TreeItem
                      itemId={`${projectItemId(project.code)}/loading`}
                      label={<Skeleton variant="text" width={120} />}
                    />
                  )}
                </TreeItem>
              );
            })}
          </SimpleTreeView>
        </Paper>

        <Box
          sx={{ flexGrow: 1, display: "flex", flexDirection: "column", gap: 2 }}
        >
          {selectedVersionId == null ? (
            <Alert severity="info">
              {t("reference.crf.add.selectVersion")}
            </Alert>
          ) : (
            <TableContainer
              component={Paper}
              sx={{ maxHeight: "calc(100vh - 220px)" }}
            >
              <Table size="small" stickyHeader>
                <TableHead>
                  <TableRow>
                    <TableCell>{t("crf.table.column.code")}</TableCell>
                    <TableCell>{t("crf.table.column.name")}</TableCell>
                    <TableCell>
                      {t("reference.crf.add.column.reference")}
                    </TableCell>
                    <TableCell align="right">
                      {t("crf.table.column.actions")}
                    </TableCell>
                  </TableRow>
                </TableHead>
                <TableBody>
                  {(forms.data ?? []).map((form) => (
                    <TableRow key={form.id} hover>
                      <TableCell>{form.code}</TableCell>
                      <TableCell>{form.name}</TableCell>
                      <TableCell>
                        <Switch
                          size="small"
                          checked={form.reference}
                          disabled={setReference.isPending}
                          onChange={(e) =>
                            setReference.mutate({
                              id: form.id,
                              reference: e.target.checked,
                            })
                          }
                        />
                      </TableCell>
                      <TableCell align="right">
                        <Tooltip title={t("crf.table.action.openDetail")}>
                          <IconButton
                            size="small"
                            aria-label={t("crf.table.action.openDetail")}
                            onClick={() =>
                              navigate({
                                to: "/references/crf/$formId",
                                params: { formId: String(form.id) },
                                // Carry where the user came from, so the
                                // form's back control returns here.
                                search: { from: "/references/crf/add" },
                              })
                            }
                          >
                            <LaunchIcon fontSize="small" />
                          </IconButton>
                        </Tooltip>
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </TableContainer>
          )}
        </Box>
      </Box>
    </Box>
  );
}
