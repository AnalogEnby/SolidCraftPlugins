# Diamond Knurl — experimental guide

1. Select one complete external cylindrical side face.
2. Run **Diamond Knurl — Generate** from the Model menu or ribbon.
3. Set groove spacing, relief height, helix angle, edge margin and overlap.
4. Wait for the mesh file to be saved successfully. Then run **Diamond Knurl — Insert** as a separate command to import it into the design.

The generated knurl is a separate mesh sleeve: the diamond ridges stand proud of the original cylinder surface, the valleys meet the base radius, and the inner wall overlaps the cylinder. It is not fused to the source body. Generate and Insert are separate commands because SolidCraft publishes plugin file writes only after each plugin call succeeds. Use a Boolean or mesh union where a single printable body is required.

Only complete analytic external cylinders are supported by this initial adapter. Internal bores and placed assembly occurrences are refused. Partial cylindrical patches, cones and multi-face selection are not supported. The geometry is not yet GUI/runtime verified; use a copy of your design when testing.
