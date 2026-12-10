import { createFileRoute } from "@tanstack/react-router";

import { ReferencePagesPage } from "../../../../features/reference";

export const Route = createFileRoute("/_authed/_layout/references/")({
  component: ReferencePagesPage,
});
