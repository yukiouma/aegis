import { createFileRoute } from "@tanstack/react-router";

import { CrfReferenceFormListPage } from "../../../../../features/reference";

export const Route = createFileRoute("/_authed/_layout/references/crf/")({
  component: CrfReferenceFormListPage,
});
