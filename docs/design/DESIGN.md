# PIXEL ERA: Aero × pixel design system
Windows 7 Aero is the frame and controls. Pixel art is limited to the logo, file icons, mascot "Bit", thumbnails, drive blocks and progress segments. Light theme only.
## Colour
Aero #4C9BD6, Deep #1B5F9E, Light #DCEFFA, Window #F7F9FC, White #FFFFFF, Toolbar #EAF3FA, Selection #CDE8F8, Border #A8C7DF, Text #1B1B1B, Secondary #606060, Success #4A9B50, Warning #E6A23C, Error #C94C4C. Added: heading #003399.
## Type and space
Segoe UI, Tahoma fallback. 12px body, 14px section, 18px page title. Consolas for paths. Spacing 4, 8, 12, 16.
## Dimensions
Title 30, address row 30, toolbar 30, status 26, taskbar 40, navigation pane 190, button min 75×23, row 24.
## Glass, borders, shadows
- Glass on window frame, taskbar and Start menu only: rgba(180,212,240,.68), blur 8px, top highlight to 50%.
- Window: 1px #1F3A55, 1px white inner line, radius 8 top and 6 bottom, shadow 0 8 28 at 50%.
- Panels: 1px Border, radius 3, no shadow.
## Control states (gradients split at 50%)
| State | Gradient | Border |
|---|---|---|
| Rest | #F2F2F2 → #EBEBEB / #DDD → #CFCFCF | #707070 |
| Hover | #EAF6FD → #D9F0FC / #BEE6FD → #A7D9F5 | #3C7FB1 |
| Active | #C4E5F6 → #68B3DB | #2C628B |
| Disabled | flat #F4F4F4, text #838383 | #ADB2B5 |

Selected row: #EBF4FD → #CDE8F8, border #7DA2CE. Focus: 1px dotted #000 inside controls.
## Responsive
Below 760px the window fills the screen and the navigation pane stacks above content.
