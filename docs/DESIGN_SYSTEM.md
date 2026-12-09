# Product identity and design tokens

**Direction:** a quiet capture utility with a recognizable clipped-corner mark and an indigo focus color. Keep the capture itself visually dominant. The floating tray is an action surface, not a second notification center. This is a starter specification, not an artboard or implemented UI.

## Name and visual references

**Clipora** is the owner-selected provisional name. It is not covered by the earlier name search and has not been legally cleared. Raycast, Linear, CleanShot X and Shottr are quality references only; do not reproduce their designs or assets. Use native window conventions, accessible focus and a keyboard-first command flow rather than a webpage-style layout.

## Earlier candidates (not selected)

Preliminary web screen used quoted names with screenshot/clipboard terms. No exact same-category product emerged from the returned results; a search miss does not establish legal availability.

| Candidate | Identity idea | Preliminary collision signal |
| --- | --- | --- |
| **Nimbrec** | Compact wordmark; cloud-like negative space inside a clipped frame. | No same-category hit in this limited search. May imply cloud storage; make “stored on this device” explicit. |
| **Velunip** | Soft wordmark with a precise crop cursor; strongest neutral visual fit. | Anagram noise; search response reported possible exact usage outside this category, not independently corroborated. |
| **Recortiva** | Spanish-friendly; two crop corners side by side in the mark. | Weak possible exact marketplace seller collision surfaced; descriptiveness may also limit distinctiveness. |
| **Cliporla** | Clip + border; distinctive clipped-corner mark; broad enough for captures and clipboard. | No same-category hit in this pass. Provisional lead, not adopted. |
| **Trazonube** | A hand-drawn stroke leaving a capture frame. | Similar “Trazo Nube” branding in design/digital production surfaced; weakest clearance candidate. |

Before adoption: check exact and phonetic variants across GitHub (including repo titles), Microsoft Store, package registries, relevant domains, WIPO and target-market trademark databases and classes. Check the mark/logo too; document date, search terms and results. No name, handle or domain was reserved.

## Semantic tokens

| Role | Dark | Light | Use |
| --- | --- | --- | --- |
| `bg.canvas` | #0F172A | #F8FAFC | Window background |
| `bg.surface` | #1E293B | #FFFFFF | Cards, floating tray |
| `text.primary` | #F1F5F9 | #0F172A | Headings and primary text |
| `text.muted` | #CBD5E1 | #475569 | Metadata, instructions |
| `brand.accent` | #6366F1 | #6366F1 | Brand mark, not the default small text/button fill pair |
| `brand.secondary` | #06B6D4 | #06B6D4 | Decorative accent; never conveys status alone |
| `action.fill` / `action.text` | #4338CA / #FFFFFF | #4338CA / #FFFFFF | Primary buttons with visible bounds/focus |
| `focus.ring` | #67E8F9 | #4338CA | 2 DIP ring plus contrasting separation; maps to system colors in high contrast |

Centralize semantic and component styles with CSS variables, Tailwind and shared shadcn/ui components; native surfaces should map to the same semantic names when feasible. Prefer Segoe UI Variable (fallback Segoe UI), Cascadia Mono if installed (fallback Consolas) for code, and system high-contrast brushes when requested. Suggested scale: 12 / 14 / 18 / 24 DIP; spacing 4 / 8 / 12 / 16 / 24 DIP; radii 6 / 10 / 14 DIP. UI icons use one original or license-reviewed outline family; no ShareX or commercial competitors’ assets. Use 120–180 ms opacity transitions only where they clarify state; no delay before overlay interaction. Disable nonessential animation with reduced motion and use an opaque surface if effects hurt legibility or performance.

## Component behavior

- **Capture overlay:** show a precise selection border and dimensions in physical pixels. Esc cancels; support keyboard adjustments and confirmation. Hint labels should not obscure the region. Announce relevant state without announcing every mouse move.
- **Floating tray:** one thumbnail for one capture, grouped with count and keyboard-browsable list for several. Primary actions reachable without hover; context actions can be secondary. Respect each monitor's available work area. Don't activate the window on appearance. Hold visible while hovered, focused, pinned or dragged; expiry only dismisses UI. Offer tray/hotkey access after expiry. Report “copied” and “saved” independently.
- **History:** show a useful empty state and distinguish no results, loading, and missing/unavailable file. Lazy-load thumbnails, preserve keyboard focus during updates and use a labeled delete action. At small widths prioritize preview and primary action; allow long translated strings and zoom without truncating essentials.
- **Accessibility gates:** UI Automation labels for icon actions and grouped items; logical tab order, visible focus, Esc and focus return; no color-only meaning. Check text at 4.5:1 for normal text, 3:1 for large text, and 3:1 for relevant control boundaries/focus indicators. Test at 200% plus Windows high contrast; the palette alone does not establish WCAG compliance.
