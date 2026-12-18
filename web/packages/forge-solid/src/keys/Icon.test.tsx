import { render } from "@solidjs/testing-library";
import { describe, expect, test } from "vitest";
import { Button } from "./Button.tsx";
import { Icon, isIconName, renderGlyph } from "./Icon.tsx";
import { IconKey } from "./IconKey.tsx";

describe("Icon", () => {
  test("classes by weight, hidden unless titled, sized", () => {
    const { container } = render(() => (
      <>
        <Icon name="play" />
        <Icon name="eye" weight="fill" size={18} title="Visible" />
        <Icon name="x" weight="bold" size="2em" />
      </>
    ));
    const [play, eye, x] = Array.from(container.querySelectorAll("i"));
    expect(play.className).toBe("ph ph-play");
    expect(play).toHaveAttribute("aria-hidden", "true");
    expect(play.style.fontSize).toBe("var(--icon-key)");
    expect(eye.className).toBe("ph-fill ph-eye");
    expect(eye).not.toHaveAttribute("aria-hidden");
    expect(eye).toHaveAttribute("title", "Visible");
    expect(eye.style.fontSize).toBe("18px");
    expect(x.className).toBe("ph-bold ph-x");
    expect(x.style.fontSize).toBe("2em");
  });

  test("renderGlyph turns Phosphor names into icons and passes anything else through", () => {
    expect(isIconName("folder-open")).toBe(true);
    expect(isIconName("eye:fill")).toBe(true);
    expect(isIconName("eye:thin")).toBe(false);
    expect(isIconName("⎘")).toBe(false);
    expect(isIconName("Folder")).toBe(false);
    expect(renderGlyph("⎘")).toBe("⎘");
    const { container } = render(() => <span>{renderGlyph("eye:fill")}</span>);
    const icon = container.querySelector("i") as HTMLElement;
    expect(icon.className).toBe("ph-fill ph-eye");
    expect(icon.style.fontSize).toBe("1.2em");
  });

  test("IconKey sizes its glyph by key size", () => {
    const { getByTitle } = render(() => (
      <>
        <IconKey glyph="gear" title="big" />
        <IconKey glyph="×" size={18} title="mid" />
        <IconKey glyph="×" size={17} title="small" />
      </>
    ));
    const face = (title: string) => getByTitle(title).firstElementChild as HTMLElement;
    expect(face("big").style.fontSize).toBe("12px");
    expect(face("big").style.width).toBe("24px");
    expect(face("big").querySelector("i")?.className).toBe("ph ph-gear");
    expect(face("mid").style.fontSize).toBe("11px");
    expect(face("small").style.fontSize).toBe("10px");
    expect(face("small").textContent).toBe("×");
  });

  test("Button maps variants to tones and puts its icon before the label", () => {
    const { getByText } = render(() => (
      <>
        <Button variant="primary">Primary</Button>
        <Button icon="copy">Duplicate</Button>
        <Button variant="danger" icon={<b>!</b>}>
          Delete
        </Button>
      </>
    ));
    const primary = getByText("Primary");
    expect(primary.style.color).toBe("var(--ink-on-accent-key)");
    const dup = getByText("Duplicate");
    expect(dup.firstElementChild?.querySelector("i")?.className).toBe("ph ph-copy");
    const del = getByText("Delete");
    // An element icon is built once.
    expect(del.querySelectorAll("b")).toHaveLength(1);
    expect(del.style.color).toBe("var(--danger-key-ink)");
  });
});
