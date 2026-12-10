import type { CrfItemDetail } from "../../../shared/api";

/**
 * Order annotations the same way the form's `domainAnnotations` list
 * is ordered — within a single owner (form / item / option / unit),
 * chips for the first domain annotation appear first, then the
 * second, and so on. Annotations whose domain annotation is not in the
 * map (orphaned, e.g. the server returned a domain annotation the
 * page hasn't seen yet) fall to the end.
 *
 * Shared by the project's form view and the reference form view, so
 * that the two colour their chips identically.
 */
export function sortByDomainAnnotationOrder<
  T extends { domainAnnotationId: number; id: number },
>(
  annotations: T[],
  indexByDomainAnnotationId: Map<number, number>,
): T[] {
  const fallback = Number.MAX_SAFE_INTEGER;
  return [...annotations].sort((a, b) => {
    const ai =
      indexByDomainAnnotationId.get(a.domainAnnotationId) ?? fallback;
    const bi =
      indexByDomainAnnotationId.get(b.domainAnnotationId) ?? fallback;
    if (ai !== bi) return ai - bi;
    // Stable tie-breaker: keep insertion order within a single
    // domain annotation. `Array.sort` is stable in modern engines,
    // so this only matters if we later add a non-stable sort.
    return a.id - b.id;
  });
}

/**
 * Order every annotation an item owns — its own, and its options' and
 * units' — by the position of their domain annotation.
 *
 * Shared by the project's form view and the reference form view, so
 * that the two colour their chips identically.
 */
export function sortItemDetailAnnotations(
  itemDetail: CrfItemDetail,
  indexByDomainAnnotationId: Map<number, number>,
): CrfItemDetail {
  return {
    ...itemDetail,
    annotations: sortByDomainAnnotationOrder(
      itemDetail.annotations,
      indexByDomainAnnotationId,
    ),
    options: itemDetail.options.map((option) => ({
      ...option,
      annotations: sortByDomainAnnotationOrder(
        option.annotations,
        indexByDomainAnnotationId,
      ),
    })),
    units: itemDetail.units.map((unit) => ({
      ...unit,
      annotations: sortByDomainAnnotationOrder(
        unit.annotations,
        indexByDomainAnnotationId,
      ),
    })),
  };
}
