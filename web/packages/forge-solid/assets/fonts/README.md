# Fonts

IBM Plex (SIL Open Font License 1.1, `PLEX-OFL-1.1.txt`), self-hosted and
subset to Latin, as Forge sets its type. No page loads them from a CDN.

| File | Face | Source |
|---|---|---|
| `plex-sans.woff2` | IBM Plex Sans, variable 100–700 (3.201) | agent-ui/web's subset |
| `plex-mono-regular.woff2` | IBM Plex Mono 400 (2.3) | agent-ui/web's subset |
| `plex-mono-medium.woff2` | IBM Plex Mono 500 (2.3) | agent-ui/web's subset |
| `plex-mono-semibold.woff2` | IBM Plex Mono 600 (2.3) | `IBMPlexMono-SemiBold.ttf` 2.3, cut to the mono files' 215 codepoints |

The DS loads Mono 600 (six components set mono labels at 600 or 700), which
agent-ui never needed. The SemiBold was made with fonttools:

```
pyftsubset IBMPlexMono-SemiBold.ttf --flavor=woff2 \
  --unicodes=U+0020-007E,U+00A0-00FF,U+0131,U+0152-0153,U+2013-2014,U+2018-201A,U+201C-201E,U+2020-2022,U+2026,U+2030,U+2039-203A,U+2190-2193,U+2212,U+2713 \
  --output-file=plex-mono-semibold.woff2
```

Phosphor (MIT, `../phosphor/LICENSE.txt`) is the snapshot's
`vendor/phosphor/`, unchanged: @phosphor-icons/web 2.1.2.
