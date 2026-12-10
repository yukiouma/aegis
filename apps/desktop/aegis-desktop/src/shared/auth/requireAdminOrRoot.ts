import { redirect } from "@tanstack/react-router";

import { api } from "../api";

/**
 * Gate a route on the current user's role. Only `root` and `admin`
 * may enter; everyone else is bounced to the home page (they're
 * authenticated, just not authorized for the section).
 *
 * A failing `current_user` call counts as "not authorized" rather
 * than "not logged in": the parent `/_authed` guard has already
 * confirmed the user is logged in by the time this runs, so we
 * redirect home, not to `/login`.
 */
export async function requireAdminOrRoot(): Promise<void> {
  let role: string | undefined;
  try {
    role = (await api.getCurrentUser()).role;
  } catch {
    role = undefined;
  }
  if (role !== "root" && role !== "admin") {
    throw redirect({ to: "/" });
  }
}
