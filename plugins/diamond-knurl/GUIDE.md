# Diamond Knurl — experimental guide

1. Select one complete cylindrical side face.
2. Run **Diamond Knurl** from the Model menu or ribbon.
3. Set groove spacing, relief depth, crossing angle, edge margin and overlap.
4. Run **Create**.

The generated knurl is a separate mesh sleeve. It overlaps the original cylinder but is not fused to it. Use a Boolean or mesh union where a single printable body is required.

Only complete analytic cylinders are supported by this initial adapter. Partial cylindrical patches, cones and multi-face selection are not supported. The geometry is not yet GUI/runtime verified; use a copy of your design when testing.
