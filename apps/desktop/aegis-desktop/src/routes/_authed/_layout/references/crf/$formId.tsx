import { createFileRoute } from "@tanstack/react-router";

import { CrfReferenceFormDetailPage } from "../../../../../features/reference";

export const Route = createFileRoute("/_authed/_layout/references/crf/$formId")(
  {
    component: CrfReferenceFormDetailPage,
  },
);
