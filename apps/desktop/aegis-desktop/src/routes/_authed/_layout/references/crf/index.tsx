import { createFileRoute } from "@tanstack/react-router";

import { CrfReferenceFormListPage } from "../../../../../features/reference";

export const Route = createFileRoute("/_authed/_layout/references/crf/")({
  // The search keyword the catalogue filters by. It lives in the
  // address so that a trip through the read-only form returns to the
  // catalogue with the filter still applied.
  validateSearch: (raw): { q?: string } => ({
    q: typeof raw.q === "string" && raw.q !== "" ? raw.q : undefined,
  }),
  component: CrfReferenceFormListPage,
});
