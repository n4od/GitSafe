# Bundled fonts

These woff2 files are self-hosted because the Tauri webview never talks to the
network (the CSP is closed), so a webfont cannot be fetched at runtime.

| Family        | File                              | Axis                     |
| :------------ | :-------------------------------- | :----------------------- |
| Sora          | `Sora.woff2`                      | variable, weight 400–800 |
| Manrope       | `Manrope.woff2`                   | variable, weight 200–800 |
| IBM Plex Mono | `IBMPlexMono-{400,500,600}.woff2` | three static weights     |

Faces are declared in `src/styles/fonts.css` and wired into `@theme` in
`src/styles/tokens.css` (`--font-display`, `--font-sans`, `--font-mono`).

## Source and licence

Downloaded from [Google Fonts](https://fonts.google.com) (latin subset). All
three families are licensed under the **SIL Open Font License 1.1**, which
permits bundling and redistribution:

- Sora — <https://fonts.google.com/specimen/Sora>
- Manrope — <https://fonts.google.com/specimen/Manrope>
- IBM Plex Mono — <https://fonts.google.com/specimen/IBM+Plex+Mono>
- OFL text — <https://openfontlicense.org>

To refresh them, re-fetch the latin woff2 files for each family/weight and keep
the filenames above.
