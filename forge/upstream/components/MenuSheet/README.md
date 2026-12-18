Floating menu sheet: 22px rows, tick · label · shortcut · arrow.

```jsx
<MenuSheet items={[{label:"Save",shortcut:"Ctrl S"},{label:"Export",shortcut:"Ctrl E",disabled:true,reason:"Bake lightmaps first"},{separator:true},{label:"Delete",danger:true}]} />
```

- Submenus open on hover, immediately — to the right, flipping left when there's more room there, sliding up to stay on screen.
- **Disabled:** keep the row (menus keep their shape); label `--ink-disabled`, tick `--ink-disabled-glyph`, shortcut/arrow `--ink-disabled-key`. No hover, no submenu, no action. Hide an item only when it can never apply in this context.
