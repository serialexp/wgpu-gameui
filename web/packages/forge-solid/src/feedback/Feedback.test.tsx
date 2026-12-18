import { fireEvent, render } from "@solidjs/testing-library";
import { createSignal } from "solid-js";
import { describe, expect, test, vi } from "vitest";
import { Badge } from "./Badge.tsx";
import { Banner } from "./Banner.tsx";
import { BusyDots } from "./BusyDots.tsx";
import { EmptyState } from "./EmptyState.tsx";
import { Placeholder } from "./Placeholder.tsx";
import { Skeleton } from "./Skeleton.tsx";
import { Spinner } from "./Spinner.tsx";
import { StatusDot } from "./StatusDot.tsx";
import { Toast } from "./Toast.tsx";
import { Tooltip } from "./Tooltip.tsx";

describe("Badge", () => {
  test("tones are caps and tracked; hue chips are not, unless caps says so", () => {
    const { getByText } = render(() => (
      <>
        <Badge tone="baked">baked</Badge>
        <Badge hue={290}>claude</Badge>
        <Badge hue={145} caps>
          ci
        </Badge>
        <Badge caps={false}>draft</Badge>
      </>
    ));
    expect(getByText("baked").style.textTransform).toBe("uppercase");
    expect(getByText("baked").style.fontSize).toBe("9px");
    expect(getByText("claude").style.textTransform).toBe("none");
    expect(getByText("claude").style.fontSize).toBe("9.5px");
    expect(getByText("ci").style.textTransform).toBe("uppercase");
    expect(getByText("draft").style.textTransform).toBe("none");
  });

  test("a hue tints the plate and ink and overrides the tone", () => {
    const { getByText } = render(() => (
      <Badge tone="error" hue={200}>
        forge
      </Badge>
    ));
    expect(getByText("forge").getAttribute("style")).toContain("oklch(0.44 0.08 200)");
    expect(getByText("forge").getAttribute("style")).not.toContain("danger-chip");
  });

  test("the icon sits in its own 8px span before the label; a tone follows its prop", () => {
    const [tone, setTone] = createSignal<"stale" | "live">("stale");
    const { getByText } = render(() => (
      <Badge tone={tone()} icon="▲">
        2 warnings
      </Badge>
    ));
    expect(getByText("▲").style.fontSize).toBe("8px");
    const chip = getByText("2 warnings");
    expect(chip.getAttribute("style")).toContain("--warn-chip-top");
    setTone("live");
    expect(chip.getAttribute("style")).toContain("--live-top");
  });
});

describe("Banner", () => {
  test("each tone has its glyph and leading rule", () => {
    const { container } = render(() => (
      <>
        <Banner>info</Banner>
        <Banner tone="warn">warn</Banner>
        <Banner tone="error">error</Banner>
      </>
    ));
    const icons = [...container.querySelectorAll("i")].map((i) => i.className);
    expect(icons).toEqual(["ph ph-info", "ph ph-warning", "ph ph-x-circle"]);
    const banners = [...container.children] as HTMLElement[];
    expect(banners[0].getAttribute("style")).toContain("border-left: 2px solid var(--accent)");
    expect(banners[2].getAttribute("style")).toContain("var(--danger-rule)");
  });
});

describe("BusyDots", () => {
  test("three dots, staggered 0.15s apart", () => {
    const { container } = render(() => <BusyDots />);
    const dots = [...(container.firstElementChild as HTMLElement).children] as HTMLElement[];
    expect(dots.map((d) => d.style.animationDelay)).toEqual(["0s", "0.15s", "0.3s"]);
  });
});

describe("EmptyState", () => {
  test("title, hint and the accent action, which calls onAction", () => {
    const onAction = vi.fn();
    const { getByText, container } = render(() => (
      <EmptyState height={128} title="No entities" hint="Select something" action="Create Entity" onAction={onAction} />
    ));
    expect((container.firstElementChild as HTMLElement).style.height).toBe("128px");
    expect(container.querySelector("i")?.className).toBe("ph ph-tray");
    getByText("Select something");
    fireEvent.click(getByText("Create Entity"));
    expect(onAction).toHaveBeenCalledTimes(1);
  });

  test("no title, hint or action renders only the glyph", () => {
    const { container } = render(() => <EmptyState glyph="folder-open" />);
    const root = container.firstElementChild as HTMLElement;
    expect(root.children).toHaveLength(1);
    expect(root.querySelector("i")?.className).toBe("ph ph-folder-open");
  });
});

describe("Placeholder", () => {
  test("image: labelled image role, 16:9 unless a height is given, and a caption", () => {
    const { getByRole, getByText } = render(() => <Placeholder label="Preview · 320×180" />);
    const img = getByRole("img", { name: "Preview · 320×180" });
    expect(img.getAttribute("style")).toContain("aspect-ratio: 16 / 9");
    getByText("Preview · 320×180");
  });

  test("image: the default caption is Image; an empty label hides it", () => {
    const a = render(() => <Placeholder height={60} round />);
    const img = a.getByRole("img", { name: "Image placeholder" });
    expect(img.style.height).toBe("60px");
    expect(img.style.borderRadius).toBe("50%");
    expect(img.getAttribute("style")).not.toContain("aspect-ratio");
    a.getByText("Image");
    a.unmount();
    const b = render(() => <Placeholder label="" />);
    expect(b.queryByText("Image")).toBeNull();
  });

  test("text: one bar per line, the last short; the count follows the prop", () => {
    const [lines, setLines] = createSignal(3);
    const { getByRole } = render(() => <Placeholder kind="text" lines={lines()} />);
    const root = getByRole("img", { name: "Text placeholder" });
    const widths = () => [...root.children].map((b) => (b as HTMLElement).style.width);
    expect(widths()).toEqual(["100%", "92%", "58%"]);
    setLines(1);
    expect(widths()).toEqual(["100%"]);
    setLines(5);
    expect(widths()).toEqual(["100%", "92%", "97%", "64%", "58%"]);
  });

  test("the kind can change after mount", () => {
    const [kind, setKind] = createSignal<"image" | "text">("image");
    const { getByRole } = render(() => <Placeholder kind={kind()} />);
    getByRole("img", { name: "Image placeholder" });
    setKind("text");
    getByRole("img", { name: "Text placeholder" });
  });
});

describe("Skeleton", () => {
  test("one shimmering bar per width", () => {
    const { container } = render(() => <Skeleton lines={["80%", "40%"]} />);
    const bars = [...(container.firstElementChild as HTMLElement).children] as HTMLElement[];
    expect(bars.map((b) => b.style.width)).toEqual(["80%", "40%"]);
    expect(bars[0].style.animation).toBe("var(--motion-shimmer)");
  });
});

describe("Spinner", () => {
  test("sized ring, 16px by default", () => {
    const { container } = render(() => (
      <>
        <Spinner />
        <Spinner size={24} />
      </>
    ));
    const [a, b] = [...container.children] as HTMLElement[];
    expect(a.style.width).toBe("16px");
    expect(b.style.height).toBe("24px");
  });
});

describe("StatusDot", () => {
  test("running and waiting breathe; pulse overrides either way", () => {
    const { container } = render(() => (
      <>
        <StatusDot tone="running" />
        <StatusDot tone="waiting" />
        <StatusDot tone="ok" />
        <StatusDot tone="ok" pulse />
        <StatusDot tone="running" pulse={false} />
      </>
    ));
    const anim = [...container.children].map((d) => (d as HTMLElement).style.animation);
    expect(anim.map((a) => a.includes("forge-dot-breathe"))).toEqual([true, true, false, true, false]);
  });

  test("the breathing rules are added to the document once, with a reduced-motion opt-out", () => {
    render(() => (
      <>
        <StatusDot />
        <StatusDot />
      </>
    ));
    const sheets = [...document.head.querySelectorAll("style")].filter((s) =>
      s.textContent?.includes("forge-dot-breathe"),
    );
    expect(sheets).toHaveLength(1);
    expect(sheets[0].textContent).toContain("prefers-reduced-motion:reduce");
  });

  test("a title makes it a labelled image; off is an empty socket with no breathing hook", () => {
    const [tone, setTone] = createSignal<"off" | "error">("off");
    const { getByRole } = render(() => <StatusDot tone={tone()} size={8} title="Failed" />);
    const off = getByRole("img", { name: "Failed" });
    expect(off.hasAttribute("data-forge-dot")).toBe(false);
    expect(off.getAttribute("style")).toContain("--socket-fill");
    setTone("error");
    const lit = getByRole("img", { name: "Failed" });
    expect(lit.hasAttribute("data-forge-dot")).toBe(true);
    expect(lit.style.width).toBe("8px");
    const bare = render(() => <StatusDot />);
    expect((bare.container.firstElementChild as HTMLElement).hasAttribute("role")).toBe(false);
  });
});

describe("Toast", () => {
  test("title, optional body, and a close key only when onClose is set", () => {
    const onClose = vi.fn();
    const a = render(() => <Toast tone="ok" title="Export finished" body="12 meshes" onClose={onClose} />);
    a.getByText("12 meshes");
    fireEvent.click(a.getByText("×"));
    expect(onClose).toHaveBeenCalledTimes(1);
    a.unmount();
    const b = render(() => <Toast title="Level saved" />);
    b.getByText("Level saved");
    expect(b.queryByText("×")).toBeNull();
  });
});

describe("Tooltip", () => {
  test("shows on hover with no delay and hides on leave", () => {
    const { getByText, queryByText } = render(() => (
      <Tooltip label="Snap to grid" shortcut="⇧G">
        <button type="button">Snap</button>
      </Tooltip>
    ));
    expect(queryByText("Snap to grid")).toBeNull();
    const host = getByText("Snap").parentElement as HTMLElement;
    fireEvent.mouseEnter(host);
    expect(getByText("⇧G").style.fontFamily).toBe("var(--font-mono)");
    fireEvent.mouseLeave(host);
    expect(queryByText("Snap to grid")).toBeNull();
  });

  test("pinned stays up; side picks the outward edge", () => {
    const [side, setSide] = createSignal<"top" | "right">("top");
    const { getByText } = render(() => (
      <Tooltip label="Pinned" side={side()} pinned>
        <span>x</span>
      </Tooltip>
    ));
    const tip = getByText("Pinned");
    expect(tip.style.bottom).toBe("calc(100% + 7px)");
    setSide("right");
    expect(tip.style.left).toBe("calc(100% + 7px)");
    expect(tip.style.bottom).toBe("");
  });
});
