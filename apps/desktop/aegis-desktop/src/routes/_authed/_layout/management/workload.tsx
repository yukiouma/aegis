import { createFileRoute } from "@tanstack/react-router";

import { WorkloadPage } from "../../../../features/workload/pages/WorkloadPage";

// The page lives under `/_authed/_layout/management`, whose route
// guard turns away a caller who is not an administrator or a root
// user — so the page inherits the Management section's authorization
// and needs none of its own.
export const Route = createFileRoute("/_authed/_layout/management/workload")({
  component: WorkloadPage,
});
