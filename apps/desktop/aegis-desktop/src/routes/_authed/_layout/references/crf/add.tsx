import { createFileRoute } from "@tanstack/react-router";

import { requireAdminOrRoot } from "../../../../../shared/auth/requireAdminOrRoot";
import { AddCrfReferenceFormPage } from "../../../../../features/reference";

export const Route = createFileRoute("/_authed/_layout/references/crf/add")({
  // The chosen CRF version, the project that owns it and the search
  // keyword the form list is filtered by. They live in the address so
  // that a trip through the read-only form returns to the same list.
  validateSearch: (raw): { q?: string; versionId?: number; project?: string } => ({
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
  // Pathful route that gates the marking page on the current user's
  // role. Only `root` and `admin` may enter; everyone else is bounced
  // to the home page (they're authenticated, just not authorized to
  // change a reference state).
  beforeLoad: async () => {
    await requireAdminOrRoot();
  },
  component: AddCrfReferenceFormPage,
});
