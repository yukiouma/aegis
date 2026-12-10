export * from "./pages";
export * from "./data/list";

// The pieces the reference feature reuses. The reference form view is
// the project's form view without its editing, so it needs the item
// row, the annotation area and the annotation ordering — and nothing
// else. Exporting the whole component and detail surface would put
// the editing dialogs and the annotation mutations in the reference
// feature's reach.
export { useCrfFormDetail } from "./data/detail";
export {
  CrfAnnotationArea,
  CrfItemRow,
  annotationColor,
  sortByDomainAnnotationOrder,
  sortItemDetailAnnotations,
} from "./components";
