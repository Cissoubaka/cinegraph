# CineGraph — mechanics sheet

Source: `D:\statgraph\cinegraph.exe` (VB.NET WinForms, assembly "CineGraph" 1.0.0.0, product "StatGraph", 2009).
Addresses below are .NET method tokens (MethodDef) read from the IL with the Craft Anything managed reader.
Nothing here is copied code: these are the rules, written in plain words, that the Rust rebuild implements.

## How it was decompiled
- `core_target_open` on the original, then Ghidra (Deep mode): `native_functions_list` finds exactly one native
  function, `entry` at 0x452d1e, whose pseudocode (`native_function_pseudocode`, evidence
  ev_76f2bb77…) is only `_CorExeMain();`, a jump into the .NET runtime. `native_function_pseudocode` at a method body
  (e.g. 0x441728) answers "Ghidra could not disassemble code at this address": the whole program is .NET IL,
  which Ghidra's x86 decompiler cannot read. `native_strings_find` finds none of the UI texts, because they live in
  the .NET user-string heap (`native_bytes_find` finds them as UTF-16 at 0x4506e5, evidence ev_c62ff180…).
- So the code was decompiled with the .NET reader: `managed_assembly_show` (ev_3a1814a1…) and
  `managed_members_list` with full IL listings for every type (ev_d994b62d… for Form1, ev_fb2f6dd8… for the other
  forms), then read method by method. The constants below were checked against the `ldc` instructions of each body.

## Method addresses and the constants read in their code
| Method | Token | Address (VA) | Constants / rule found in the IL |
|---|---|---|---|
| Form1::InitializeComponent | 0x0600004c | 0x425904 | client 816×709; TrackBar2 max 45 value 40; TrackBar1 max 50000 value 10000 (hidden); group boxes at x 627 |
| Form1::majgraph | 0x060000bb | 0x428654 | `ldc.r8 1.5`, `3000` (px per m/s = T^1.5/3000); `0.7853981633974483` (π/4 arrow heads) × `10` px; pen width `3` (known speed, Brown); `ldc.r4 10000` (half length of infinite lines); picture at (H−`500`, `30`+V−`500`), size × (1 + zoom/`20`); crosses ±`10`, ±`7` (selected), ±`5`, circle `12` px for a centre |
| Form1::.ctor | 0x060000bc | 0x42d7e4 | the 20 status texts Etat0…Etat19; arrays of `11` data points and `101` construction items |
| Form1::Form1_MouseClick | 0x060000bf | 0x42db24 | pick box ±`4` px (174 uses); max `10` data points; max `100` items (`1000` in the Point tool, an overflow bug: the rebuild keeps 100); copy offset `10`; vector by 2 points: V = 3000/T^`1.5` × (dx²+dy²)^`0.5` |
| Form1::Form1_MouseDown | 0x060000c1 | 0x4334f0 | drag starts on items first, then data points, pick ±`4` |
| Form1::Form1_MouseMove | 0x060000c2 | 0x4339b4 | snapping ±`4` px to data points, known speed tips, construction points, vector tips |
| Form1::InitForm2 | 0x060000cb | 0x43a1d8 | direction radio from Pt2 (same y → Horizontale, same x → Verticale, else Inclinée) |
| Form1::Button6_Click | 0x060000d1 | 0x43a5d4 | magnitude = Round(value × `10000`) / `10000` |
| Form1::SaveXML / OpenXML | 0x060000d8 / 0x060000d9 | 0x43adc0 / 0x43b288 | .cin XML layout (below) |
| Form1::comparaison | 0x060000df | 0x43c510 | match box ±`6` px; ratio in (`0.9`, `1.1`) and (`0.8`, `1.2`) |
| Form1::CorrectionAuto | 0x060000e1 | 0x43ce08 | distances (dx²+dy²)^`0.5`; error = abs((theo−V)/theo) × `100`; student total Truncate(sum × `100`)/`100` |
| Form1::TrackBar2_Scroll | 0x060000f8 | 0x441728 | T = Round(Pow(`10`, slider/`10`)) |
| Form1::AnalyserLeBilan… | 0x060000fc | 0x4418a8 | solvable rule (one centre or two perpendiculars) |
| Form1::MEPImage | 0x060000f6 | 0x440d28 | snapshot of the drawings; zoom only before the first validation |
| Form2::RadioButton1/2_CheckedChanged | 0x06000126 / 0x06000127 | 0x443104 / 0x4431fc | horizontal: Pt2 = (Pt2bis.x, y); vertical: Pt2 = (x, Pt2bis.y) |
| Form2::TextBox1_TextChanged | 0x0600012b | 0x44350c | non-numeric last character removed; magnitude known |
| Form5::Button1_Click | 0x06000146 | 0x443f8c | password compared with setting `mdp` (default "[REDACTED]"); wrong → "Mot de passe erronné." |
| Form8::ReCalcTrace / calculbox2 | 0x0600016e / 0x0600016b | 0x445200 / 0x444d84 | drawings follow the picture; preview at 1/`20` |

## Window (Form1::InitializeComponent 0x0600004c)
- Client size 816 x 709, title "CineGraph" (rebuild: neutral title "Cinématique graphique"), centred on screen.
- Menu bar (h 24): "Résolution" (1- Charger une image, 2- Faire le bilan des vitesses, 3- Analyser le bilan,
  4- Associer vecteurs et vitesses, 5- Analyser le résultat), "Fichier" (Enregistrer, Ouvrir, Imprimer, Nouveau,
  Mise en page de l'image, Zoom Curseur), "Menu prof" (Débloquer, Changer le mot de passe,
  Mettre en mémoire un corrigé, Comparer avec un corrigé, Corriger le bilan cinématique).
- Right column x=627: "Etude en cours" (y 27, 177x212, tree view), "Outils standards" (y 245, 177x131,
  6 icon buttons 2 rows: Nouveau, Ouvrir, Enregistrer / Imprimer, Mise en page, Zoom curseur),
  "Tracés complémentaires" (y 382, 176x252: Point, Droite par 2 points, Droite perpendiculaire,
  Copie de vecteur, Vecteur par 2 points, Nouveau vecteur, Cercle; buttons 121x28 at x 33).
- "Définition du vecteur" panel (Module [text] m.s-1, "Suivant >") replaces the tools panel while a new vector is defined.
- Scale slider "Echelle" at the bottom left (y 640, 0..45, default 40), status bar (y 687) shows the current state text.
- Drawing area = the form itself; the picture is drawn at (H-500, 30+V-500) form pixels.

## States (status bar texts, Form1::.ctor 0x060000bc)
Etat0 "En attente de commande", Etat1 "Choisir l'image du système à étudier", Etat2 "Localiser un point particulier",
Etat3 "Glisser, puis relacher le bouton pour déposer ce point", Etat4 "Cliquer pour valider la direction",
Etat5 "Localiser un point", Etat6 "Situer un premier point de passage", Etat7 "Situer un second point de passage",
Etat8 "Choisir une droite ou une vitesse", Etat9 "Choisir un point de départ du vecteur",
Etat10 "Orienter et diriger ce vecteur", Etat11 "Sélectionner un vecteur existant", Etat12 "Donner un module au vecteur",
Etat13 "Sélectionner un point de départ", Etat14 "Sélectionner un point d'arriver", Etat17 "Choisir un vecteur à associer",
Etat18 "Choisir un centre", Etat19 "Placer le cercle". Tool buttons toggle their state (click again = Etat0).
Right click during any construction cancels it (Etat0).

## Limits
- Data points (bilan des vitesses): max 10 (Form1_MouseClick 0x060000bf, `compteurPT >= 10`).
- Construction items: max 100 (arrays of 101, `compteurTC >= 100`).
- Pick / snap radius: strictly within ±4 px on x and y (all mouse handlers).

## Scale (TrackBar2_Scroll 0x060000f8, majgraph 0x060000bb, MouseClick 0x060000bf)
- T = round(10^(slider/10)); slider 0..45, default 40 → T = 10000.
- Drawing: pixels per m/s = T^1.5 / 3000 (default 333.33 px per m/s).
- Vector by 2 points: magnitude (m/s) = length_px × 3000 / T^1.5.
- "Nouveau vecteur" magnitude typed in m/s, rounded to 4 decimals (Button6_Click 0x060000d1).

## Drawing (majgraph 0x060000bb)
- Background white; picture scaled by (1 + zoom/20).
- Data point: blue cross ±10; selected → red double cross ±7; centre of rotation → blue circle Ø12.
- Known direction + unknown magnitude → blue infinite line through the point.
- Known magnitude + direction → brown arrow, pen width 3, tip = point + unit(direction) × V × px_per_ms
  (reversed when "Sens" is toggled), arrow heads 10 px at ±45°. Tip = snap point "PtExt".
- Label in brown at the point: "Vitesse.N <comment>" (+ "\n<V> m.s-1" when known), or "\nCentre.N <comment>".
- Point (type 1): cross ±10 in its colour. Line (type 2): dashed infinite line, cross ±5 at its first point.
  Circle (type 3): dashed circle (centre, point on circle), cross ±5. Vector (type 4): arrow in its colour, width 1,
  heads 10 px ±45°, label "\n<V> m.s-1", or "Vitesse.k\n<V> m.s-1" when associated to data point k.
- Snap marker: green small double cross ±2. Default construction colour black; double click an item → colour picker.

## Constructions (MouseClick 0x060000bf, MouseMove 0x060000c2)
- Point: one click → P.n.
- Droite par 2 points: 2 clicks (snap to data points, vector tips, construction points) → L.n.
- Droite perpendiculaire: click a line/vector (by its first point) or a data point with a direction → new line
  through that point, direction rotated 90° (dx,dy) → (dy,-dx) → L.n.
- Copie de vecteur: click a known velocity or a vector → copy offset by (+10,+10), same magnitude → V.n.
- Vecteur par 2 points: start, end → V.n with magnitude from length.
- Nouveau vecteur: type magnitude, "Suivant >", click start, click direction → V.n.
- Cercle: click centre, click a point on circle → L.(n-1) radius line + C.n.
- Drag any point with the left button (Etat0) → moves it (direction point moves with it), with snapping.
- Right click on an item in Etat0 → "Voulez vous supprimer ..." confirmation, then delete (items shift down).

## Data point dialog (Form2, InitForm2 0x060000cb)
Title "Détail de la donnée cinématique  : N". Direction: Inconnue / Horizontale / Verticale / Inclinée (+ "Modifier",
then click to set the direction). Sens: "Changer" (enabled when magnitude known). Module: Inconnu / Connu + value m.s-1.
Centre de rotation: Oui / Non (Oui disables the other groups). Commentaire associé.

## Solving (AnalyserLeBilan 0x060000fc, CorrectionAuto 0x060000e1)
- More than one known magnitude → " Système non résoluble.".
- A data point flagged centre → that is the CIR (I).
- Otherwise, with exactly one known velocity and one point with known direction but unknown magnitude, I is the
  intersection of the two perpendiculars to the velocity directions.
- Parallel perpendiculars → translation: every unknown speed = the known speed.
- Number of CIRs ≠ 1 → non résoluble; else " Système résoluble.".
- ω = V_known / |I A|; theoretical speed of each unknown point P (not given, not centre) = ω × |I P|.
- Error for P = |theo − associated vector magnitude| / theo × 100 %.
- Student report (5- Analyser le résultat): "     Erreur relative : <sum of errors truncated to 2 decimals> %".
- Teacher report: "Vitesse k = <theo> m.s-1 soit <err> % d'erreur" per point.

## Teacher mode (Form5, Dialog1, comparaison 0x060000df)
- Password default "[REDACTED]" (MySettings DefaultSettingValue), changeable, kept in user settings.
- Comparison with a stored correction: point counts (manquants / en trop), points matched within ±6 px,
  wrongly defined points (direction/magnitude flags differ), speeds within 10 % (ratio 0.9..1.1) and 20 % (0.8..1.2),
  totally wrong, then the expected results from CorrectionAuto.

## Files (.cin, SaveXML 0x060000d8, OpenXML 0x060000d9)
XML root `CineGraph version="0.0"` with `BAME/ACTION` (index 0 holds IMAGE path), `TRACEANNEXE/ELEMENT`,
`CARACTERISTIQUE/COMPTEURS` (compteurPT, compteurTC, echelle, hscroll, vscroll, zoom), `RESULTAT/ACTION` (CONNU, INDES).
Booleans "True"/"False"; numbers with the system decimal separator.

## Picture layout (Form8, MEPImage 0x060000f6, ReCalcTrace 0x0600016e)
Horizontal / vertical position 500..1000 (default 500), zoom steps ±1 (scale 1 + zoom/20, only before the first
validation); drawings follow the picture when it moves.

## Known differences in the rebuild
- Magnitudes read from a file keep their decimals (the original rounded data-point magnitudes to integers on load).
- Double click on "Vitesse.N" in the tree opens the association window (the original's handler failed silently).
- Printing (PrintDocument1_PrintPage, token 0x060000e5, VA 0x43d9ec): the page uses the drawing's screen coordinates;
  header "CINEGRAPH                le <date>" at x 10, y = zoomed picture height + (V − 500), or y 10 without a picture,
  font Arial 12 bold italic (Form7, token 0x06000154). With "Bilan du corrigé" the original runs comparaison() but
  draws nothing more. The rebuild renders the drawing to an HTML page with the same header position (neutral name)
  and opens the system print dialog through the browser.
- Zoom curseur (menu and button, ZoomCurseurToolStripMenuItem_Click 0x060000fb / Button12_Click 0x060000f7): starts
  LoupeCurseur.exe from the program's own folder, as the original does (it wrote the embedded copy there first);
  the rebuild expects the file to be present (LoupeCurseur.exe on Windows, LoupeCurseur on Linux; beside the
  program or in the current folder) and shows a message if it is missing. The magnifier is closed with
  the program (Form1_FormClosing).
- CIR intersection: the original computes it with line slopes, which gives NaN when a perpendicular is vertical
  (e.g. a horizontal known velocity); the rebuild computes the same point with a determinant, so it works there too.
- Floating values are single precision like the original (3,3 m/s gives 9,99 % instead of 10 %, as in the original).
