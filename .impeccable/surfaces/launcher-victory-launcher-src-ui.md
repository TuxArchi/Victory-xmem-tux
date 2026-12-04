---
version: 1
slug: "launcher-victory-launcher-src-ui"
primary_target: "launcher/victory-launcher/src/ui"
related_targets: []
---

# Surface: VIctory Launcher (all screens + pipeline progress window)

Scope: the egui launcher window (Inicio, Partidas, Mantenimiento, Registro, Ajustes) and the standalone pipeline-progress window. Mode: Operate.

Audience/job: non-technical Linux players; pick the game folder, install once, then press Jugar. Constraints: egui 0.31 native (no CSS, no backdrop blur), GPL-redistributable assets only, launcher must stay light while the game runs. Pinned by the user: Aurora / gradient UI, Söhne-like type (Geist, OFL, chosen because Söhne cannot be redistributed).

## Direction contract

THESIS: The aurora is not decoration; it is the port's state, read live. Refuses the category default of a cover-art banner over a grey list with a big green Play.

OWN-WORLD: Indigo night ground (#0c0e24) with an indigo-tinted sheet (#12143a); aurora field of violet #5b4bff, magenta #ff4f9a, teal #2fe0c0, amber #ffb648 for warnings. Geist for UI, Geist Mono for machine facts (commits, paths, sizes). Exactly two planes: aurora field and content sheet. Hierarchy by Geist scale and weight, hairline dividers instead of boxes. The most intense hue (magenta) is reserved for the active job or action.

STORY: The player sees at once whether the game is ready, installing, or blocked, and what to press; details and maintenance sit one level down.

FIRST VIEWPORT: 200px indigo rail with wordmark and five nav items. Main area: aurora field across the top ~45% 46px Geist heading of the state, one sentence, a Geist Mono line of facts (port, cache, backend), white primary button (Jugar / Instalar / Elegir carpeta) plus one ghost action. Overlapping sheet below: four stats divided by hairlines (GPU, RAM, Juego, Port) and three status rows (update, image settings, dependencies).

Signature move: the aurora field reflects state: dim violet without a game, drifting with magenta advancing across the field as queued steps complete while busy, full three-band aurora when ready, amber band on error. The pipeline window draws progress as the aurora filling its width.

FORM: grounded candidate 4 of 7 ("infrared satellite loop: the gradient is the data"), seed:de29767c114b072c.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
