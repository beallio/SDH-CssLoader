import { DialogButton, Focusable } from "@decky/ui";
import { ImSpinner5 } from "react-icons/im";

export type LoadStatus = "loading" | "empty" | "error" | "ok";

// Shared loading, empty and error view; render it only when status is not "ok".
export function StatusMessage({
  status,
  message,
  onRetry,
}: {
  status: Exclude<LoadStatus, "ok">;
  message?: string;
  onRetry?: () => void;
}) {
  const text =
    message ??
    (status === "loading" ? "Loading…" : status === "empty" ? "No themes found." : "Something went wrong.");
  return (
    <Focusable
      style={{
        display: "flex",
        flexDirection: "column",
        alignItems: "center",
        justifyContent: "center",
        gap: "1em",
        padding: "2em 1em",
        textAlign: "center",
      }}
    >
      <style>{`@keyframes CSSLoader_StatusSpin { to { transform: rotate(360deg); } }`}</style>
      {status === "loading" && (
        <ImSpinner5 size={32} style={{ animation: "CSSLoader_StatusSpin 1s linear infinite" }} />
      )}
      <span style={{ fontSize: "1.1em" }}>{text}</span>
      {status === "error" && onRetry && (
        <DialogButton style={{ width: "fit-content", minWidth: "10em" }} onClick={onRetry}>
          Retry
        </DialogButton>
      )}
    </Focusable>
  );
}
