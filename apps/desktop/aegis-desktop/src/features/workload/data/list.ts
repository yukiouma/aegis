import { useQuery } from "@tanstack/react-query";

import { api, type ApiError, type UserWorkload } from "../../../shared/api";
import { queryKeys } from "../../../shared/query";

/**
 * The workload of every user who is carrying something.
 *
 * The desktop never writes this data, so the query asks again when the
 * page is mounted — the reader wants what the server holds now, not a
 * cached answer from earlier in the session.
 */
export function useUserWorkload() {
  return useQuery<UserWorkload[], ApiError>({
    queryKey: queryKeys.workload.list(),
    queryFn: () => api.listUserWorkload(),
    refetchOnMount: "always",
    staleTime: 0,
  });
}
