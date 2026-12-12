import { ReactNode } from "react";
import { Modal } from "./Modal";

export function ConfirmDialog({ title, children, confirmLabel, cancelLabel = "Cancel", danger, busy, error, onConfirm, onCancel }: {
  title: string; children: ReactNode; confirmLabel: string; cancelLabel?: string; danger?: boolean;
  busy?: boolean; error?: string | null; onConfirm: () => void; onCancel: () => void;
}) {
  return (
    <Modal title={title} onClose={onCancel}>
      <div className="form confirm">
        {children}
        {error && <p className="error">{error}</p>}
        <footer className="modal-foot">
          <button className="btn" onClick={onCancel} autoFocus>{cancelLabel}</button>
          <button className={`btn ${danger ? "danger-solid" : "primary"}`} disabled={busy} onClick={onConfirm}>{confirmLabel}</button>
        </footer>
      </div>
    </Modal>
  );
}
