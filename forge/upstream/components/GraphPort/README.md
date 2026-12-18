Typed socket on a GraphNode. Colour = type: `--port-float` grey, `int` teal, `bool` red, `vector` violet, `color` yellow, `texture` magenta, `shader` green, `string` orange, `object` blue, `exec` white arrowhead, `any` dim grey.

```jsx
<GraphPort type="color" connected state="target" />
```

- Filled = connected; hollow ring = open. Never encode type by shape except exec (control flow).
- States are host-driven while a wire is in hand: target (valid, grows with a halo), refused (danger rim), dim (30%).
