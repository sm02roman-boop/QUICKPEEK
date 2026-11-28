import type { Backend, Description } from "../services/backend";
import { InfoCard } from "./InfoCard";

/** The information card shown when a viewer cannot display its file. */
export function Fallback(props: { item: Description; note: string; token: string; backend: Backend }) {
  const item: Description = { ...props.item, view: "file", note: props.note };
  return <InfoCard item={item} token={props.token} backend={props.backend} />;
}
