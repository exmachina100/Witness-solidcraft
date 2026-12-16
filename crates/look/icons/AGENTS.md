# UI icons: read before drawing or assigning one

Read [STYLE_GUIDE.md](STYLE_GUIDE.md) first.

1. Check `design/review.json`: an id listed as final, or an alias of one, is not redrawn without an
   explicit instruction. Never mark your own artwork final.
2. Draw fresh. SolidCraft's earlier artwork is not a source: not traced, not recoloured, not from
   the git history. The author's Witness 3D icons (`web/src/app/icons.js` there) may be reused.
3. Edit the SVG master, or start one with
   `python3 -B crates/look/icons/design/tools/author/new_icon.py my_icon --base empty`. Use an alias
   when both the meaning and the shape are shared.
4. Look at it at 16, 24 and 64 px, light and dark.
5. Run `cargo xtask icons` and `cargo test -p solidcraft-look`.

`design/requested_icons.txt` is the runtime audit: regenerate it with `UPDATE_ICON_MANIFEST=1 cargo
test -p solidcraft-ui-egui --test icon_audit`. Paths and the review page: [README.md](README.md).
