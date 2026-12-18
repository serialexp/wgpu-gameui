import { fireEvent, render } from "@solidjs/testing-library";
import { describe, expect, test, vi } from "vitest";
import { DocumentTabs } from "./DocumentTabs.tsx";
import { Modal } from "./Modal.tsx";
import { Sheet } from "./Sheet.tsx";
import { SpanTabs } from "./SpanTabs.tsx";

describe("Sheet", () => {
  test("a region labelled by its title; the tone draws a status icon", () => {
    const { getByRole } = render(() => (
      <Sheet title="Sign in" description="Use your studio account." tone="info">
        <span>body</span>
      </Sheet>
    ));
    const region = getByRole("region");
    expect(region).toHaveAccessibleName("Sign in");
    expect(getByRole("img")).toHaveAttribute("aria-label", "Info");
  });

  test("with onSubmit it is a form, and Enter in a text input submits; not in a checkbox", () => {
    const onSubmit = vi.fn();
    const { getByRole, getByLabelText } = render(() => (
      <Sheet title="Sign in" onSubmit={onSubmit}>
        <input aria-label="name" />
        <input aria-label="remember" type="checkbox" />
        <textarea aria-label="notes" />
      </Sheet>
    ));
    expect(getByRole("form")).toBeInTheDocument();
    fireEvent.keyDown(getByLabelText("remember"), { key: "Enter" });
    fireEvent.keyDown(getByLabelText("notes"), { key: "Enter" });
    fireEvent.keyDown(getByLabelText("name"), { key: "Enter", shiftKey: true });
    expect(onSubmit).not.toHaveBeenCalled();
    fireEvent.keyDown(getByLabelText("name"), { key: "Enter" });
    expect(onSubmit).toHaveBeenCalledTimes(1);
  });

  test("footer shows meta and actions; center wraps the surface", () => {
    const { getByText, getByRole } = render(() => (
      <Sheet title="t" meta={<span>v1.2</span>} actions={<button type="button">Go</button>} center align="start" />
    ));
    expect(getByText("v1.2")).toBeInTheDocument();
    expect(getByText("Go")).toBeInTheDocument();
    const wrap = getByRole("region").parentElement as HTMLElement;
    expect(wrap.style.alignItems).toBe("flex-start");
  });

  test("surfaceProps reach the surface", () => {
    const { getByRole } = render(() => <Sheet title="t" surfaceProps={{ "aria-describedby": "x" }} />);
    expect(getByRole("region")).toHaveAttribute("aria-describedby", "x");
  });
});

describe("Modal", () => {
  test("focus moves to [data-autofocus], Esc closes without reaching outer listeners, focus returns", () => {
    const opener = document.createElement("button");
    document.body.append(opener);
    opener.focus();
    const onClose = vi.fn();
    const outer = vi.fn();
    document.addEventListener("keydown", outer);
    const { getByRole, getByLabelText, unmount } = render(() => (
      <Modal
        title="Rename"
        onClose={onClose}
        actions={
          <span data-autofocus>
            <input aria-label="name" />
          </span>
        }
      >
        Pick a name.
      </Modal>
    ));
    const dialog = getByRole("dialog");
    expect(dialog).toHaveAttribute("aria-modal", "true");
    expect(dialog).toHaveAccessibleName("Rename");
    expect(document.activeElement).toBe(getByLabelText("name"));
    fireEvent.keyDown(getByLabelText("name"), { key: "Escape" });
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(outer).not.toHaveBeenCalled();
    unmount();
    expect(document.activeElement).toBe(opener);
    document.removeEventListener("keydown", outer);
    opener.remove();
  });

  test("the backdrop dismisses only when asked to, and never through the card", () => {
    const onClose = vi.fn();
    const { getByRole, unmount } = render(() => <Modal title="t" onClose={onClose} />);
    fireEvent.mouseDown(getByRole("dialog").parentElement as HTMLElement);
    expect(onClose).not.toHaveBeenCalled();
    unmount();
    const dismissable = render(() => <Modal title="t" onClose={onClose} dismissOnBackdrop role="alertdialog" />);
    const card = dismissable.getByRole("alertdialog");
    fireEvent.mouseDown(card);
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.mouseDown(card.parentElement as HTMLElement);
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});

const TABS = [
  { id: "a", label: "Alpha" },
  { id: "b", label: "Beta", disabled: true, reason: "Locked" },
  { id: "c", label: "Gamma", count: 4, dirty: true },
  { id: "d", label: "Delta" },
];

describe("SpanTabs", () => {
  test("uncontrolled: starts on the first tab and clicks select, except a disabled one", () => {
    const onChange = vi.fn();
    const { getByRole } = render(() => <SpanTabs tabs={TABS} onChange={onChange} />);
    const tab = (name: string) => getByRole("tab", { name: new RegExp(name) });
    expect(tab("Alpha")).toHaveAttribute("aria-selected", "true");
    expect(tab("Alpha")).toHaveAttribute("tabindex", "0");
    fireEvent.click(tab("Beta"));
    expect(onChange).not.toHaveBeenCalled();
    expect(tab("Beta")).toHaveAttribute("title", "Locked");
    fireEvent.click(tab("Gamma"));
    expect(onChange).toHaveBeenCalledWith("c");
    expect(tab("Gamma")).toHaveAttribute("aria-selected", "true");
    expect(tab("Alpha")).toHaveAttribute("tabindex", "-1");
  });

  test("arrows move and select, skipping disabled tabs and wrapping; Home and End jump", () => {
    const onChange = vi.fn();
    const { getByRole } = render(() => <SpanTabs tabs={TABS} onChange={onChange} />);
    const tab = (name: string) => getByRole("tab", { name: new RegExp(name) });
    fireEvent.keyDown(tab("Alpha"), { key: "ArrowRight" });
    expect(onChange).toHaveBeenLastCalledWith("c");
    expect(document.activeElement).toBe(tab("Gamma"));
    fireEvent.keyDown(tab("Gamma"), { key: "ArrowLeft" });
    expect(onChange).toHaveBeenLastCalledWith("a");
    fireEvent.keyDown(tab("Alpha"), { key: "ArrowLeft" });
    expect(onChange).toHaveBeenLastCalledWith("d");
    fireEvent.keyDown(tab("Delta"), { key: "ArrowRight" });
    expect(onChange).toHaveBeenLastCalledWith("a");
    fireEvent.keyDown(tab("Alpha"), { key: "End" });
    expect(onChange).toHaveBeenLastCalledWith("d");
    fireEvent.keyDown(tab("Delta"), { key: "Home" });
    expect(onChange).toHaveBeenLastCalledWith("a");
  });

  test("controlled: the value prop wins; count shows and the dirty dot only while inactive", () => {
    const { getByRole, getByText } = render(() => <SpanTabs tabs={TABS} value="d" />);
    expect(getByRole("tab", { name: /Delta/ })).toHaveAttribute("aria-selected", "true");
    fireEvent.click(getByRole("tab", { name: /Alpha/ }));
    expect(getByRole("tab", { name: /Delta/ })).toHaveAttribute("aria-selected", "true");
    const gamma = getByRole("tab", { name: /Gamma/ });
    expect(getByText("4")).toBeInTheDocument();
    expect(gamma.children).toHaveLength(3);
    const active = render(() => <SpanTabs tabs={TABS} value="c" />);
    expect(active.getByRole("tab", { name: /Gamma/ }).children).toHaveLength(2);
  });
});

describe("DocumentTabs", () => {
  const DOCS = [
    { id: "a", label: "scene.vox" },
    { id: "b", label: "model.lua", dirty: true },
  ];

  test("click and Enter select; the dirty dot turns into the close key on hover", () => {
    const onChange = vi.fn();
    const onClose = vi.fn();
    const { getByRole, queryByText, getByText } = render(() => (
      <DocumentTabs docs={DOCS} value="a" onChange={onChange} onClose={onClose}>
        <div>content</div>
      </DocumentTabs>
    ));
    const model = getByRole("tab", { name: /model\.lua/ });
    fireEvent.click(model);
    expect(onChange).toHaveBeenLastCalledWith("b");
    fireEvent.keyDown(getByRole("tab", { name: /scene\.vox/ }), { key: "Enter" });
    expect(onChange).toHaveBeenLastCalledWith("a");
    expect(model.textContent).toBe("model.lua");
    fireEvent.mouseEnter(model);
    const close = model.lastElementChild as HTMLElement;
    expect(close.textContent).toBe("×");
    onChange.mockClear();
    fireEvent.click(close);
    expect(onClose).toHaveBeenCalledWith("b");
    expect(onChange).not.toHaveBeenCalled();
    expect(queryByText("content")).not.toBeNull();
    expect(getByText("⋯")).toBeInTheDocument();
  });
});
