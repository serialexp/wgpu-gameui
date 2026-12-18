Dialog shell: dimmed, blurred backdrop, status-gradient footer, focus trap, Esc → onClose, focus restored on close. For the common cases use AlertDialog / ConfirmDialog / PromptDialog instead of assembling keys by hand.

```jsx
<Modal title="Bake lighting" onClose={close} actions={<><Button onClick={close}>Cancel</Button><span data-autofocus><Button variant="primary" onClick={bake}>Bake</Button></span></>}>…</Modal>
```

Keys right-aligned, primary last. inline = absolute within its parent (for previews).
