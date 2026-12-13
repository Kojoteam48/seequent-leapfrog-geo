<h1 align="center">Seequent Leapfrog Geo - 3D Geological Modelling Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-4c9a2a?style=flat" alt="Version v1.0"></p>
​
<p align="center"><i>Seequent Leapfrog Geo - implicit modelling, drillhole data, geological surfaces, Leapfrog</i></p>

<p align="center"><img src="./assets/cover.png" alt="Seequent Leapfrog Geo on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Download for Windows 10/11</h2>

<p align="center">
  <a href="https://kojoteam48.github.io/seequent-leapfrog-geo/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Seequent Leapfrog Geo

Seequent Leapfrog Geo is a 3D geological modelling application from Seequent, built for geologists who construct subsurface models from drillhole, surface, and geophysical data using implicit modelling workflows on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8-core 3.0 GHz or faster |
| RAM | 16 GB | 32 GB or more |
| GPU | DirectX 11 with 2 GB VRAM | Dedicated GPU with 4 GB VRAM or more |
| Storage | 10 GB free space | SSD with 50 GB free space |
| Drillhole data | CSV, DHX, or ODBC source | Validated drillhole database with collar, survey, assay tables |

## Recipes

### Recipe 1: Import a drillhole dataset from CSV

Load collar, survey, and assay tables into a new drillhole object.

1. Right-click the Drillholes folder and choose Import Drillholes.
2. Select Collar, Survey, and Assay as the table types for each CSV file.
3. Map the column headers to the required fields in the importer dialog.
4. Choose the correct collar elevation and depth units, then click Import.

**Gotcha:** Survey tables must be sorted by depth per hole, or interval associations fail silently on import.

### Recipe 2: Build a geological model from an intrusion surface

Create an implicit model that honours mapped contacts and drillhole intervals.
​
1. Right-click the Geological Models folder and select New Geological Model.
2. Set the model extents and choose a surface or lithology volume as the input.
3. Add an Intrusion or Deposit as a new volume inside the model.
4. Assign the drillhole lithology codes to the volume and click Build.

**Gotcha:** Unassigned lithology codes default to the background volume, so check the assignment list before building.

### Recipe 3: Generate a vein system from interval data

Model a folded or faulted vein using interval selections and a structural trend.

1. Open the Geological Models folder and add a Vein System volume.
2. Set the vein type to a surface or a folded vein as needed.
3. Select the drillhole intervals that intersect the vein.
4. Define the structural trend and click Build to generate the mesh.

**Gotcha:** Intervals thinner than the model resolution get skipped; lower the surface resolution in the vein settings if veins vanish.

### Recipe 4: Estimate a resource with the Estimator

Run a grade estimate on a built geological model and export a report.

1. Right-click the model and choose New Estimator.
2. Set the estimation domain to your mineralised volume.
3. Configure the variogram and search ellipsoid parameters.
4. Select the assay field, define cut-offs, and click Estimate.
5. Export the resulting block model and report.

**Gotcha:** Estimator requires a valid geological model with closed volumes; open or self-intersecting meshes halt the run.

### Recipe 5: Export a model to a 3D interchange format

Share the built model with downstream software or stakeholders.

1. Right-click the object to export, such as a surface or mesh.
2. Choose Export and pick a format such as OBJ, DXF, or VTK.
3. Set the coordinate system and unit scale in the export dialog.
4. Choose the export folder and confirm.

**Gotcha:** Leapfrog models built in local coordinates may not align after export; check the CRS before sharing.

### Recipe 6: Refresh a model after new drillholes arrive

Update a geological model without rebuilding every object manually.

1. Import the new drillhole data into the existing Drillholes folder.
2. Right-click the affected geological model and choose Rebuild.
3. Review the changed volume boundaries in the scene.
4. Re-run any estimators or surfaces that depend on the model.

**Gotcha:** Rebuilding does not automatically refresh linked estimators; trigger them manually or they will reflect old data.

## FAQ

### How does Leapfrog Geo handle drillhole data validation?

The importer and the Drillhole Data view flag missing surveys, overlapping intervals, and mismatched collar depths, so fix those errors before building any geological model.

### Can I share a Leapfrog Geo project with a colleague who lacks the software?

Yes. Export individual objects or the full scene to formats like OBJ, DXF, or PDF scenes, and use the free Leapfrog Viewer for read-only project access.

### What file types does the geological model importer accept for surfaces?

Surfaces can come from DXF, OBJ, VTK, and point cloud formats, and mapped contacts can be imported from drillhole interval tables.

### Why does my estimator produce empty blocks?
​
The estimate likely ran outside the mineralised volume or the search ellipsoid is too small for the sample spacing; verify the domain assignment and ellipsoid dimensions.

## Notes

Seequent Leapfrog Geo is a commercial product of Seequent Limited. Windows is a trademark of Microsoft Corporation. Feature names, dialogs, and file formats described here reflect the current Windows release and may change between versions.

<!-- m:1e59a99f72 -->

