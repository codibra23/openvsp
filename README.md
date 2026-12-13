<h1 align="center">Openvsp - Parametric Aircraft Geometry Modeler for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Openvsp - parametric aircraft design, 3D geometry modeling, aerodynamic analysis, NASA design tool</i></p>

<p align="center"><img src="./assets/cover.png" alt="Openvsp on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install on Windows 10/11</h2>

<p align="center">
  <a href="https://codibra23.github.io/openvsp/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Openvsp

Openvsp is NASA's open source parametric aircraft design tool. Engineers use it to build and modify 3D geometry for conceptual studies, then run aerodynamic and structural analysis on the resulting models. A native Windows build ships with scripting support for automation.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core or higher |
| RAM | 4 GB | 16 GB |
| GPU | OpenGL 2.1 capable | Dedicated GPU with OpenGL 3.3+ |
| Storage | 500 MB free | 2 GB free for models and exports |
| Runtime | Visual C++ redistributable | Latest VC++ redistributable and Python 3 for scripting |

## Recipes

### Recipe 1: Build a wing from a pod and airfoil

Create a simple lifting surface by adding a wing component and attaching an airfoil section.
​
1. Open the Geom Browser and click the Wing button in the toolbar.
2. In the Wing geometry screen, set Span and Root Chord in the Planar section.
3. Open the Section tab, click Airfoil, and pick an NACA 4-digit file from the airfoils folder.
4. Use the XSec tab to adjust incidence and twist per section.

**Gotcha:** If the airfoil does not appear, confirm the .af file lives in the airfoils directory that Openvsp reads at startup.

### Recipe 2: Add a fuselage pod and adjust cross sections

Model a body of revolution and tweak its shape along the length.

1. Click Pod in the toolbar to insert a new pod geometry.
2. In the Pod screen, set Length and Max Diameter.
3. Open the XSec tab and edit the length and width of each cross section.
4. Switch the cross section type to Superellipse for a blended fuselage profile.

**Gotcha:** Editing a section in the wrong mode silently resets adjacent sections, so work from nose to tail in order.

### Recipe 3: Run a VSPAERO analysis on your model

Compute lift and drag for the current geometry using the built-in solver.

1. Set the model as the active geom set in the Geom Browser.
2. Open Analysis, then VSPAERO from the menu bar.
3. Choose a Vortex Lattice or Panel method and set alpha and Mach ranges in the setup dialog.
4. Click Execute and wait for the results folder to populate.

**Gotcha:** VSPAERO writes results next to the .vsp3 file, so save the model first or the run fails silently.

### Recipe 4: Export geometry as STEP or STL

Send your design to CAD or a mesh tool in a standard file format.

1. Select the components you want to export in the Geom Browser.
2. Open File, then Export.
3. Pick STEP for CAD interchange or STL for meshing and printing.
4. Set units and tessellation options in the export dialog, then save.

**Gotcha:** STL export only includes visible geoms, so toggle hidden components on before exporting if they are part of the design.

### Recipe 5: Automate a parameter sweep with the Python API

Drive Openvsp from a script to vary geometry and collect results.

1. Install the Openvsp Python package that matches your build version.
2. In your script, call the API to load a .vsp3 file and read the wing span parameter.
3. Loop over span values, update the parameter, and call the update function each iteration.
4. Run VSPAERO through the API and write each result row to a CSV.
​
**Gotcha:** Parameter names in the API differ from the GUI labels, so dump the parameter list once and match by container ID.

### Recipe 6: Save and reload a design set

Keep related configurations in one file and switch between them.

1. Use Set, then New Set to create a named configuration.
2. Toggle component visibility to match the configuration you want.
3. Repeat for each design variant you need to keep.
4. Save the .vsp3 file and reopen it to verify the sets persist.

**Gotcha:** Sets store visibility and parameter states, not separate geometry, so edits to shared components affect every set.

## FAQ

### Can Openvsp read files from older versions?

Yes. The .vsp3 format is backward compatible for most legacy files, and the importer flags any geometry features it cannot map.

### Does Openvsp require a separate mesh generator for CFD?
​
No. VSPAERO handles its own surface and volume meshing internally. External meshers are only needed when exporting to other solvers.

### Can I run Openvsp without a GPU?
​
It runs on software OpenGL, but large models and the 3D viewer become slow. A GPU with OpenGL 3.3 or newer keeps interaction responsive.

### Where are the example models stored?

The installation ships with a models folder containing demo aircraft. Point the file dialog there or copy the .vsp3 files into your working directory.

## Notes

Openvsp is developed by NASA and released under the NASA Open Source Agreement. Windows builds are distributed through the official project channels. Aircraft names and file formats referenced here belong to their respective owners.

<!-- m:4ff6017e88 -->
