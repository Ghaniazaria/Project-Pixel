# Components (sizes in px; colours and gradients in DESIGN.md)
| Component | Specification | States |
|---|---|---|
| Window | glass frame, 7 side border | normal, maximized, hidden |
| Caption buttons | 29×19, close 46×19 red | rest, hover, pressed |
| Back / Forward | 26 circle | rest, hover, pressed |
| Breadcrumb, search | address row; search filters Explorer | link hover, focus |
| Toolbar | min 30, blue-white gradient | contextual per screen |
| Button | min 75×23, radius 3 | rest, hover, pressed, selected, disabled |
| Navigation item | 16 icon + label | hover, selected, focus |
| List view | columns Name, Date, Type, Size, Risk | sorted, hover, selected, empty |
| Details pane | 48 icon, name, path, facts | follows selection |
| Tabs | button group | selected |
| Confidence / progress | 90×11, 6 block + 2 gap | value |
| Drive bar | 220×15, cyan-blue | value; red near full (to build) |
| Pie and block map | 130 pie with legend; 10 blocks | static |
| Dialog | 420 wide, glass frame, grey button strip | Properties, confirmation |
| Context menu | min 170 | open, item hover |
| Balloon | 250, above tray, manual close | open |
| Taskbar, Start menu | 40 high; 370 two-pane menu | open, window active |
| Pixel art | 8×8 grid at 16, 20, 32, 48, 64: folder, file, disk, image, Bit | crisp edges |

Checkbox, radio, dropdown and scrollbar are native browser controls in the prototype; the engineering build should skin them to Aero.
