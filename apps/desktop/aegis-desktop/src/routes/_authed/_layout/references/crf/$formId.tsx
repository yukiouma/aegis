import { createFileRoute } from "@tanstack/react-router";

import { CrfReferenceFormDetailPage } from "../../../../../features/reference";

export const Route = createFileRoute("/_authed/_layout/references/crf/$formId")(
  {
    // Where the user opened the form from — the catalogue or the
    // marking page — and the list they were looking at: the search
    // keyword, and on the marking page the chosen version and the
    // project that owns it. The form's back control returns them to
    // it.
    validateSearch: (raw): {
      from?: "/references/crf" | "/references/crf/add";
      q?: string;
      versionId?: number;
      project?: string;
    } => ({
      from:
        raw.from === "/references/crf/add"
          ? "/references/crf/add"
          : raw.from === "/references/crf"
            ? "/references/crf"
            : undefined,
      q: typeof raw.q === "string" && raw.q !== "" ? raw.q : undefined,
      versionId:
        typeof raw.versionId === "number"
          ? raw.versionId
          : typeof raw.versionId === "string" && raw.versionId !== ""
            ? Number(raw.versionId)
            : undefined,
      project:
        typeof raw.project === "string" && raw.project !== ""
          ? raw.project
          : undefined,
    }),
    component: CrfReferenceFormDetailPage,
  },
);
