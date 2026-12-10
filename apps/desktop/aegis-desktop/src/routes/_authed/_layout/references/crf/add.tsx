import { createFileRoute, redirect } from "@tanstack/react-router";

import { api } from "../../../../../shared/api";
import { AddCrfReferenceFormPage } from "../../../../../features/reference";

// Pathful route that gates the marking page on the current user's
// role. Only `root` and `admin` may enter; everyone else is bounced
// to the home page (they're authenticated, just not authorized to
// change a reference state).
//
// The parent `/_authed` already confirmed the user is logged in by
// the time this runs, so a failing `current_user` call counts as "not
// authorized" rather than "not logged in" — we redirect home, not to
// `/login`.
export const Route = createFileRoute("/_authed/_layout/references/crf/add")({
  beforeLoad: async () => {
    let role: string | undefined;
    try {
      role = (await api.getCurrentUser()).role;
    } catch {
      role = undefined;
    }
    if (role !== "root" && role !== "admin") {
      throw redirect({ to: "/" });
    }
  },
  component: AddCrfReferenceFormPage,
});
