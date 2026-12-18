Static raised surface with Modal's header and footer, sitting in page flow — no backdrop, focus trap, Esc or drag. Use it when the container *is* the screen: sign-in, first-run setup, "no project open", settings landing. For interruptions use Modal; for movable tools use FloatingWindow; for grouping inside a surface use Panel.

```jsx
<Sheet center title="Sign in" description="Use your studio account." onSubmit={signIn}
  meta={<a href="#">Forgot password?</a>}
  actions={<Button variant="primary" onClick={signIn}>Sign in</Button>}>
  <TextField label="Email" /><TextField label="Password" />
</Sheet>
```

`center` fills the parent and centres the sheet (`align="start"` pins it near the top). Keys right-aligned, primary last. `onSubmit` makes Enter in an input submit.
