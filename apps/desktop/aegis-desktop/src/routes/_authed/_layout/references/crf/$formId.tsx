import { createFileRoute } from "@tanstack/react-router";

import { CrfReferenceFormDetailPage } from "../../../../../features/reference";

export const Route = createFileRoute("/_authed/_layout/references/crf/$formId")(
  {
    // Where the user opened the form from — the catalogue or the
    // marking page. The form's back control returns to whichever they
    // came from, and falls back to the catalogue.
    validateSearch: (raw): { from?: "/references/crf" | "/references/crf/add" } => ({
      from:
        raw.from === "/references/crf/add"
          ? "/references/crf/add"
          : raw.from === "/references/crf"
            ? "/references/crf"
            : undefined,
    }),
    component: CrfReferenceFormDetailPage,
  },
);
