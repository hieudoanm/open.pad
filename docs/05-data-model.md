# 05 — Data model

## Configuration

Persisted as JSON at platform config locations:

- macOS: `~/Library/Application Support/@open.pad/workspace/config.json`
- Windows: `%APPDATA%/@open.pad/workspace/config.json`
- Linux: `~/.config/@open.pad/workspace/config.json`

Writes are atomic (temp file + rename). A corrupt file falls back to
defaults with the broken copy preserved as `config.json.broken`.

```json
{
  "version": 1,
  "enabled": true,
  "volume_edges": true,
  "brightness_edges": true,
  "edge_margin": 0.12,
  "sensitivity": 1.0,
  "invert_direction": false,
  "channel_mode": "auto",
  "launch_at_login": false
}
```

| Field | Type | Range/enum | Default | Meaning |
| --- | --- | --- | --- | --- |
| `enabled` | bool | — | true | master listener switch |
| `volume_edges` | bool | — | true | left/right edges active |
| `brightness_edges` | bool | — | true | top/bottom edges active |
| `edge_margin` | f32 | 0.05–0.30 | 0.12 | fraction of width/height treated as edge |
| `sensitivity` | f32 | 0.25–4.0 | 1.0 | adjustment multiplier |
| `invert_direction` | bool | — | false | flip up/down polarity |
| `channel_mode` | enum | auto/always/never | auto | per-channel volume behavior |
| `launch_at_login` | bool | — | false | register login item (v1.1) |

## Runtime state (not persisted)

- capture state: running / unavailable(reason) / disabled
- active gesture: edge, contact id, accumulated displacement
- output device: name, headphone detection result, channel count
- last adjustment: parameter, value, timestamp
