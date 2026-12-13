---
id: shape-effects
title: Shape effects
summary: Give shapes a shadow, set the settings of each effect in the Format Shape pane, take an effect away, and give one shape a hand-drawn look.
keywords: effects, shadow, glow, reflection, soft edges, bevel, depth, contour, material, lighting, 3-d, rotation, perspective, remove effect, format shape, hand-drawn, sketch
site: no
---
The [Effects](ctl:ShapeEffectsMenu) button in the Shape Styles group of the Home tab has six sub-menus: Shadow, Reflection, Glow, Soft Edges, Bevel and 3-D Rotation. Each one works on the selected shapes. Select a shape first, or the items stay quiet.

DiaCraft draws the shadow, glow, soft edges and reflection that a shape has, on the page, in PNG, SVG and PDF files and in print. It draws an inner shadow too. An EMF picture shows no glow, soft edges, reflection or inner shadow.

In a PDF and in print, the blurred part of an effect is a picture of 300 dots to the inch. The shape and its words stay sharp, and you can still search the words. On a page with very large or very many blurred effects, a PDF or a print may draw some of them narrower or hard-edged, or leave them out, and DiaCraft says that something was left out or drawn approximately.

DiaCraft also draws a 3-D rotation, seen straight on (parallel), at a slant (oblique) or in perspective, with the depth of the shape behind it. See [Set a 3-D rotation](#rotation-3d) for what it leaves out.

DiaCraft draws a bevel too, on the page, in PNG, SVG and PDF files and in print: its edges slope in from the outline of the shape, in one of twelve profiles, lit by the lighting, the angle and the material you choose. See [Set a bevel, depth or contour](#format-3d) for what it leaves out.

## Give shapes a shadow {#shadow}

1. Select the shapes.
2. Choose [Effects](ctl:ShapeEffectsMenu), then [Shadow](ctl:ObjectEffectShadowGallery).
3. Choose a shadow under **Outer**.

**No Shadow** takes the shadow away. The **Inner** and **Perspective** groups have no choices yet.

The shadow of a line with arrowheads follows the line as you see it. The arrowheads cast a shadow too, and the shadow of the line stops under them.

## Take an effect away {#remove}

Each sub-menu starts with a choice that removes its effect from the selected shapes:

| Sub-menu | Choice |
|---|---|
| [Shadow](ctl:ObjectEffectShadowGallery) | **No Shadow** |
| [Reflection](ctl:ReflectionGallery) | **No Reflection** |
| [Glow](ctl:ObjectEffectGlowGallery) | **No Glow** |
| [Soft Edges](ctl:ObjectEffectSoftEdgesGallery) | **No Soft Edges** |
| [Bevel](ctl:BevelShapeGallery) | **No Bevel** |
| [3-D Rotation](ctl:_3DRotationGallery) | **No Rotation** |

One choice is one undo step. A shape that is locked against formatting keeps its effect, and the status bar says so.

The Reflection, Glow, Soft Edges and 3-D Rotation sub-menus also show the names of their groups of ready-made looks. The looks are not available yet.

## Set an effect's settings {#settings}

The **Effects** tab of the Format Shape pane has six sections. The last choice of each sub-menu of Effects opens the pane there, with the section of that effect open. These choices are **Shadow Options...**, **Reflection Options...**, **Glow Options...**, **Soft Edges Options...**, **3-D Options...** (in the Bevel sub-menu) and **3-D Rotation Options...**.

| Section | Settings |
|---|---|
| **Shadow** | Presets, Color, Transparency, Size, Blur, Angle and Distance |
| **Reflection** | Presets, Transparency, Size, Blur and Distance |
| **Glow** | Presets, Color, Size and Transparency |
| **Soft Edges** | Presets and Size |
| **3-D Format** | Top bevel and Bottom bevel, each with Width and Height; Depth and Contour, each with Color and Size; Material, Lighting and Angle |
| **3-D Rotation** | Presets, X Rotation, Y Rotation, Z Rotation, Perspective, Keep text flat and Distance from ground |

Click a section's name to close it or open it again. The pane remembers this until you close DiaCraft.

## Set a reflection, a glow or soft edges {#effect-sections}

1. Select the shapes.
2. Open the section, for example with [Effects](ctl:ShapeEffectsMenu), then [Glow](ctl:ObjectEffectGlowGallery), then **Glow Options...**.
3. Change a setting. Type a number in its box and press Enter, drag the slider under the box, or press **-** or **+** to change the number by 1.

An effect shows once its **Size** is more than 0. You can set the other settings first: they are kept.

| Setting | Range |
|---|---|
| Reflection **Transparency** and **Size** | 0% to 100% |
| Reflection **Blur** and **Distance** | 0 pt to 100 pt |
| Glow **Size** | 0 pt to 150 pt |
| Glow **Transparency** | 0% to 100% |
| Soft Edges **Size** | 0 pt to 100 pt |

A number outside its range is changed to the nearest end of the range. A length with no unit is in points, and you can type a unit with it, such as `0.1 in`.

- While you drag a slider, the shapes show the result. One drag is one undo step.
- **Presets** says **No Reflection**, **No Glow** or **No Soft Edges** while the shapes have no such effect, and **Custom** while they all have the same one. Its one choice so far is the one that takes the effect away. It sets **Size** to 0 and keeps the other settings.
- With several shapes selected, a box is blank where their values differ, and its **-** and **+** buttons are greyed. A value that you type or drag to is given to all of them.
- A reflection, a glow and soft edges are drawn on the page.

## Set a bevel, depth or contour {#format-3d}

> DiaCraft draws the bevel edges, the depth of a shape that is turned in 3-D (in the depth color) and the contour. It lights each face by where it faces, with the **Lighting**, the **Angle** and the **Material** you choose.

1. Select the shapes.
2. Choose [Effects](ctl:ShapeEffectsMenu), then [Bevel](ctl:BevelShapeGallery), then **3-D Options...**.
3. Change a setting.

- **Top bevel** and **Bottom bevel** each offer **No Bevel** and ten bevels: Round, Relaxed Inset, Cross, Slant, Angle, Soft Round, Convex, Divot, Riblet and Hard Edge. A choice sets the kind of bevel only. Set its **Width** and **Height** yourself, or the bevel has no size and shows nothing. Each kind has a profile of its own, and so has each of the two kinds that the list does not offer yet (numbers 8 and 12 in a file). The top bevel slopes the front face; the bottom bevel is behind it and shows only when a 3-D rotation turns the shape far enough.
- The **Contour** is a band of its color round the outline of the shape, as wide as its size.
- Under **Depth** and **Contour**, choose a **Color** and a **Size**.
- **Material** and **Lighting** show their choices in groups. **Angle** turns the light clockwise round the shape: at 0 it comes from the upper left, at 90 from the upper right.
- The **Lighting** choices under **Neutral** differ in how bright the light is and how deep the shade. **Warm** ones give the colors a warm tint and **Cool** ones a cool tint. Under **Special**, **Flat** shades nothing, **Two Point** adds a light from the upper right, and **Glow** and **Bright Room** give a soft, bright light.
- The **Material** choices change how the shape takes the light. **Matte** has no shine and **Warm Matte** a warm tint. **Plastic** and **Metal** have a shine, metal's in its own color. **Dark Edge** darkens the faces toward the edge, **Soft Edge** fades the sides of the depth, **Flat** shades nothing and **Wireframe** draws only the edges. **Powder** has a faint shine, and **Translucent Powder** and **Clear** let what is behind show through.
- The light counts only on a shape with a bevel. A shape that is turned in 3-D with no bevel is lit as **Three Point** and **Matte**.
- A list says **Custom** when the drawing holds a kind that the list does not offer.
- **Reset** puts the section back: no bevel, no depth, no contour, no material, no lighting, an angle of 0, a white depth color and a black contour color.

| Setting | Range | **-** and **+** change it by |
|---|---|---|
| Bevel **Width** and **Height** | 0 pt to 1584 pt | 1 pt |
| Depth and contour **Size** | 0 pt to 1584 pt | 1 pt |
| Lighting **Angle** | 0 to 359.9 degrees | 10 degrees |

## Set a 3-D rotation {#rotation-3d}

DiaCraft draws a shape with a 3-D rotation as a solid, in a parallel, an oblique or a perspective view: its face is painted as the shape is, and the sides of its depth are in the depth color. Each face is lighter or darker by where it faces; see [Set a bevel, depth or contour](#format-3d) for how to choose the light. The shape keeps its place and size for selecting, resizing, snapping and connecting. It draws this on the page, in PNG, SVG, PDF and EMF files and in print.

- In a perspective view, set by a **Perspective** above 0, the part of the shape that is turned toward you looks larger. A **Perspective** above 120 degrees is drawn as 120.
- **Distance from ground** lifts the shape toward you before it turns about its pin. A shape lifted so far that it would come into the eye is drawn flat.
- The text turns with the face of the shape, and looks narrower where the face is. With **Keep text flat** on it is not turned, and sits where the middle of its text block is seen.
- A picture on a shape seen in perspective is placed more simply than the rest of its face, and the list of what is not shown in full says so.
- The pane has no choice yet that gives a shape a parallel or oblique view. A shape has one when its file gives it one, or when you set its **RotationType** cell in the ShapeSheet window: 1 for parallel, and 3 to 6 for oblique.

1. Select the shapes.
2. Choose [Effects](ctl:ShapeEffectsMenu), then [3-D Rotation](ctl:_3DRotationGallery), then **3-D Rotation Options...**.
3. Change a setting.

| Setting | Range | Its two buttons change it by |
|---|---|---|
| **X Rotation**, **Y Rotation** and **Z Rotation** | 0 to 359.9 degrees | 10 degrees |
| **Perspective** | 0 to 120 degrees | 10 degrees |
| **Distance from ground** | -4000 pt to 4000 pt | 1 pt |

- The buttons of the three rotations go round the circle: one step back from 0 gives 350 degrees.
- A **Perspective** above 0 makes the rotation a perspective rotation. The three rotations are kept even while a shape has no 3-D rotation.
- **Keep text flat** says that the text of the shape does not turn with it.
- **Presets** has one choice so far, **No Rotation**. It sets the three rotations and **Perspective** to 0 and takes the rotation away. It keeps **Keep text flat** and **Distance from ground**.
- **Reset** puts every setting of the section back to 0, and clears **Keep text flat**.

In both of these sections, as in the others, a number outside its range is changed to the nearest end of the range, and you can type a unit with a length. With several shapes selected, a box is blank where their values differ and its two buttons are greyed. A value that you type is given to all of them. One change is one undo step.

## Give one shape a hand-drawn look {#sketch}

A shape with a sketch is drawn as if by hand: its line and the edge of its fill wobble. DiaCraft draws it on the page, in PNG, SVG, PDF and EMF pictures and on a printed page. While the sketch is on, the shape shows no shadow and none of its other effects.

The wobble of a shape depends on its `SketchSeed` cell and on the number that DiaCraft gave the shape. So two shapes with the same seed, and a copy of a shape that keeps its seed, are drawn with different wobbles. The same shape is drawn the same way each time, on the page and in every export.

The window has no button or pane for the sketch of one shape. Set it in one of two ways:

- Open the ShapeSheet of the shape and edit the six Sketch cells of **Additional Effect Properties**. `SketchEnabled` turns the sketch on. `SketchLineChange` and `SketchFillChange` are percentages: type `30` or `30%`. DiaCraft rounds the number to the nearest half percent, from 0% to 100%, so a typed `0.3` shows as `0.5%`.
- Run the command `shape.sketch` from a program that drives DiaCraft: the command line, the control channel or the MCP server.

Format Painter copies the sketch that the first shape draws, also when the shape gets it from the hand-drawn switch of the drawing, from a style or from its theme. The shape that you paint is switched on for good, so it stays sketched when the switch or the theme changes, and it keeps its own random seed (or gets one, if it has none), so its lines do not wobble in exactly the same way as those of the first shape. The other four settings follow the first shape: a setting that comes from the theme, from the drawing or from a style keeps following it, and a setting that the first shape holds itself is copied. A first shape that draws no sketch and holds no sketch setting leaves the sketch of the shape that you paint as it is, and a first shape whose own sketch switch is off turns it off. A shape that is locked against formatting keeps its look.

## A bevel or a 3-D rotation in an OpenDocument drawing {#odg-3d}

When you save a drawing as an OpenDocument drawing (`.odg`), DiaCraft also writes a bevel or a 3-D rotation as a 3-D extrusion. Another program that draws extrusions can then show the depth and the turn of the shape.

- The extrusion has a depth, a turn, a light, a material and a color for its sides. It has no bevel edge and no contour. DiaCraft keeps those in its own data in the file, so they come back when you open the file in DiaCraft again.
- Lines and connectors are written with no extrusion. Their settings are kept.
- A bevel or a rotation that a shape gets from its theme, its master or its style is written too. The shape keeps following them, also after you open the file again.
- When you take the bevel and the rotation away, the extrusion is turned off in the file.

DiaCraft also reads an extrusion:

- A 3-D shape made in another program opens with its depth, its turn, its light and its material. It has no bevel edge, because an extrusion cannot hold one.
- When you change the 3-D settings of a DiaCraft file in another program, DiaCraft takes your change and keeps the rest as you saved it. A shape that followed its theme takes the part that you changed as its own, and goes on following the theme for the rest.
- When you turn the 3-D off in another program, DiaCraft removes the rotation, the bevel and the depth of the shape.
