//! Experimental SolidCraft diamond-knurl mesh plugin.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
#[cfg(target_arch = "wasm32")]
wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

#[cfg(target_arch = "wasm32")]
use craft::plugin::{commands, files};
#[cfg(target_arch = "wasm32")]
use craft::plugin::types::{FieldFailure, PluginError};
#[cfg(target_arch = "wasm32")]
use exports::craft::plugin::entry::Guest;
#[cfg(target_arch = "wasm32")]
use serde_json::Value;
#[cfg(target_arch = "wasm32")]
use serde_json::json;
#[cfg(any(target_arch = "wasm32", test))]
use std::f64::consts::PI;

#[cfg(target_arch = "wasm32")]
struct Plugin;
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy)]
struct V3(f64, f64, f64);
#[cfg(any(target_arch = "wasm32", test))]
impl V3 {
    fn add(self, b: Self) -> Self { Self(self.0+b.0,self.1+b.1,self.2+b.2) }
    fn sub(self, b: Self) -> Self { Self(self.0-b.0,self.1-b.1,self.2-b.2) }
    fn mul(self, s: f64) -> Self { Self(self.0*s,self.1*s,self.2*s) }
    fn dot(self, b: Self) -> f64 { self.0*b.0+self.1*b.1+self.2*b.2 }
    fn cross(self, b: Self) -> Self { Self(self.1*b.2-self.2*b.1,self.2*b.0-self.0*b.2,self.0*b.1-self.1*b.0) }
    fn norm(self) -> f64 { self.dot(self).sqrt() }
    fn unit(self) -> Self { self.mul(1.0/self.norm()) }
}
#[cfg(target_arch = "wasm32")]
fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Debug, Clone, PartialEq, Eq)]
struct KnurlError {
    field: String,
    reason: String,
}

#[cfg(any(target_arch = "wasm32", test))]
impl KnurlError {
    fn new(field: &str, reason: impl ToString) -> Self {
        Self { field: field.into(), reason: reason.to_string() }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<KnurlError> for PluginError {
    fn from(error: KnurlError) -> Self {
        invalid(&error.field, error.reason)
    }
}
#[cfg(target_arch = "wasm32")]
fn vec3(v: &Value) -> Result<V3, PluginError> {
    let a=v.as_array().filter(|a|a.len()==3).ok_or_else(||invalid("faces","Expected a 3D vector."))?;
    let x=a[0].as_f64().ok_or_else(||invalid("faces","Invalid vector."))?;
    let y=a[1].as_f64().ok_or_else(||invalid("faces","Invalid vector."))?;
    let z=a[2].as_f64().ok_or_else(||invalid("faces","Invalid vector."))?;
    Ok(V3(x,y,z))
}
#[cfg(any(target_arch = "wasm32", test))]
fn smoothstep(t:f64)->f64 { let x=t.clamp(0.0,1.0); x*x*(3.0-2.0*x) }

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy)]
struct KnurlSpec {
    pitch: f64,
    depth: f64,
    angle_deg: f64,
    margin: f64,
    overlap: f64,
}

#[cfg(any(target_arch = "wasm32", test))]
fn build_obj(
    origin: V3,
    axis: V3,
    radius: f64,
    length: f64,
    spec: KnurlSpec,
    n: usize,
    nz: usize,
) -> String {
    let KnurlSpec { pitch, depth, angle_deg, margin, overlap } = spec;
    let inner = radius - overlap;
    let angle = angle_deg.to_radians();
    let (ca, sa) = (angle.cos(), angle.sin());
    let reference = if axis.2.abs() > 0.9 { V3(1.0, 0.0, 0.0) } else { V3(0.0, 0.0, 1.0) };
    let u_axis = axis.cross(reference).unit();
    let v_axis = axis.cross(u_axis).unit();
    let base = origin.sub(axis.mul(length * 0.5));
    let count = 2 * n * (nz + 1);
    let mut out = String::with_capacity(count * 48);
    out.push_str("# Diamond Knurl 0.4.0; closed annular sleeve; millimetres\n");
    for layer in 0..2 {
        for j in 0..=nz {
            let z = length * j as f64 / nz as f64;
            let envelope = if margin == 0.0 {
                1.0
            } else {
                smoothstep(z / margin).min(smoothstep((length - z) / margin))
            };
            for i in 0..n {
                let theta = 2.0 * PI * i as f64 / n as f64;
                let arc = 2.0 * PI * radius * i as f64 / n as f64;
                let a = PI * (z * ca - arc * sa) / pitch;
                let b = PI * (z * ca + arc * sa) / pitch;
                let ridge = a.sin().powi(2).min(b.sin().powi(2));
                let r = if layer == 0 { radius + depth * envelope * ridge } else { inner };
                let radial = u_axis.mul(theta.cos()).add(v_axis.mul(theta.sin()));
                let point = base.add(axis.mul(z)).add(radial.mul(r));
                out.push_str(&format!("v {:.3} {:.3} {:.3}\n", point.0, point.1, point.2));
            }
        }
    }
    let layer = (nz + 1) * n;
    out.push_str("s 1\n");
    for j in 0..nz {
        for i in 0..n {
            let a = j * n + i + 1;
            let b = j * n + (i + 1) % n + 1;
            let c = (j + 1) * n + (i + 1) % n + 1;
            let d = (j + 1) * n + i + 1;
            out.push_str(&format!("f {a} {b} {c}\nf {a} {c} {d}\n"));
        }
    }
    out.push_str("s 2\n");
    for j in 0..nz {
        for i in 0..n {
            let a = j * n + i + 1 + layer;
            let b = j * n + (i + 1) % n + 1 + layer;
            let c = (j + 1) * n + (i + 1) % n + 1 + layer;
            let d = (j + 1) * n + i + 1 + layer;
            out.push_str(&format!("f {a} {c} {b}\nf {a} {d} {c}\n"));
        }
    }
    out.push_str("s off\n");
    for (j, reverse) in [(0usize, false), (nz, true)] {
        for i in 0..n {
            let outer = j * n + i + 1;
            let outer_next = j * n + (i + 1) % n + 1;
            let inner = layer + j * n + i + 1;
            let inner_next = layer + j * n + (i + 1) % n + 1;
            if reverse {
                out.push_str(&format!("f {outer} {inner_next} {inner}\nf {outer} {outer_next} {inner_next}\n"));
            } else {
                out.push_str(&format!("f {outer} {inner} {inner_next}\nf {outer} {inner_next} {outer_next}\n"));
            }
        }
    }
    out
}

#[cfg(any(target_arch = "wasm32", test))]
fn closed_helix_angle(circumference: f64, pitch: f64, angle_deg: f64) -> Result<f64, KnurlError> {
    let requested = angle_deg.to_radians();
    let periods = (circumference * requested.sin() / pitch).round();
    if !periods.is_finite() || periods < 1.0 {
        return Err(KnurlError::new("angle_deg", "This pitch and angle cannot form a closed knurl pattern around the cylinder."));
    }
    let sine = periods * pitch / circumference;
    if !sine.is_finite() || !(0.0 < sine && sine < 1.0) {
        return Err(KnurlError::new("angle_deg", "This pitch and angle cannot form a closed knurl pattern around the cylinder."));
    }
    let closed = sine.asin();
    if (closed - requested).abs().to_degrees() > 2.0 {
        return Err(KnurlError::new("angle_deg", "The requested pitch and helix angle do not close around this circumference. Adjust pitch or angle by up to 2 degrees."));
    }
    Ok(closed.to_degrees())
}

#[cfg(any(target_arch = "wasm32", test))]
fn generate_obj(origin: V3, axis: V3, radius: f64, length: f64, spec: KnurlSpec) -> Result<String, KnurlError> {
    let KnurlSpec { pitch, depth, angle_deg, margin, overlap } = spec;
    for (field, value) in [("radius", radius), ("length", length), ("pitch_mm", pitch), ("depth_mm", depth), ("overlap_mm", overlap)] {
        if !value.is_finite() || value <= 0.0 {
            return Err(KnurlError::new(field, "Must be finite and positive."));
        }
    }
    if !angle_deg.is_finite() || !(0.0 < angle_deg && angle_deg < 90.0) {
        return Err(KnurlError::new("angle_deg", "Must be between 0 and 90 degrees."));
    }
    if !margin.is_finite() || margin < 0.0 || margin >= length * 0.5 {
        return Err(KnurlError::new("edge_margin_mm", "Must be finite and less than half the face length."));
    }
    if depth >= radius * 0.5 || overlap >= radius {
        return Err(KnurlError::new("depth_mm", "Depth or overlap is too large for this radius."));
    }
    if ![origin.0, origin.1, origin.2].iter().all(|value| value.is_finite()) {
        return Err(KnurlError::new("faces", "Cylinder origin must be finite."));
    }
    let axis_len = axis.norm();
    if !axis_len.is_finite() || axis_len < 1e-12 {
        return Err(KnurlError::new("faces", "Cylinder axis must be non-zero and finite."));
    }
    let axis = axis.unit();
    let circumference = 2.0 * PI * radius;
    const MAX_VERTICES: usize = 180_000;
    const MAX_FILE_BYTES: usize = 900_000;
    let closed_angle_deg = closed_helix_angle(circumference, pitch, angle_deg)?;
    let angle = closed_angle_deg.to_radians();
    let (ca, sa) = (angle.cos(), angle.sin());
    let min_n_value = (circumference / pitch * 2.0 * sa).ceil().max(96.0);
    let min_nz_value = (length / pitch * 2.0 * ca).ceil().max(8.0);
    if !circumference.is_finite() || !min_n_value.is_finite() || !min_nz_value.is_finite()
        || min_nz_value > MAX_VERTICES as f64 {
        return Err(KnurlError::new("pitch_mm", "Requested dimensions exceed the safe mesh budget."));
    }
    let min_n = min_n_value as usize;
    let min_nz = min_nz_value as usize;
    if min_n > 512 || min_n.saturating_mul(2).saturating_mul(min_nz + 1) > MAX_VERTICES {
        return Err(KnurlError::new(
            "pitch_mm",
            "This cylinder and groove spacing exceed the 1 MiB host file limit at the minimum safe mesh resolution. Increase groove spacing or reduce the cylinder size.",
        ));
    }
    let mut n = (circumference / pitch * 3.0 * sa).ceil().max(min_n as f64).min(512.0) as usize;
    let mut nz = (length / pitch * 3.0 * ca).ceil().max(min_nz as f64).min(MAX_VERTICES as f64) as usize;
    loop {
        let count = 2usize.saturating_mul(n).saturating_mul(nz + 1);
        if count > MAX_VERTICES {
            let factor = (MAX_VERTICES as f64 / count as f64).sqrt() * 0.98;
            let next_n = ((n as f64 * factor).floor() as usize).max(min_n);
            let next_nz = ((nz as f64 * factor).floor() as usize).max(min_nz);
            if next_n == n && next_nz == nz {
                return Err(KnurlError::new("pitch_mm", "Requested mesh exceeds the safe vertex budget."));
            }
            n = next_n;
            nz = next_nz;
            continue;
        }
        let closed_spec = KnurlSpec { angle_deg: closed_angle_deg, ..spec };
        let obj = build_obj(origin, axis, radius, length, closed_spec, n, nz);
        if obj.len() <= MAX_FILE_BYTES {
            return Ok(obj);
        }
        let factor = (MAX_FILE_BYTES as f64 / obj.len() as f64).sqrt() * 0.98;
        let next_n = ((n as f64 * factor).floor() as usize).max(min_n);
        let next_nz = ((nz as f64 * factor).floor() as usize).max(min_nz);
        if next_n == n && next_nz == nz {
            return Err(KnurlError::new(
                "pitch_mm",
                "This cylinder and groove spacing exceed the 1 MiB host file limit at the minimum safe mesh resolution. Increase groove spacing or reduce the cylinder size.",
            ));
        }
        n = next_n;
        nz = next_nz;
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn is_complete_cylinder_boundary(loops: u64, seam_edges: u64, circle_edges: u64, line_edges: u64) -> bool {
    circle_edges >= 2
        && ((loops == 2 && seam_edges == 0 && line_edges == 0)
            || (loops == 1 && seam_edges == 1 && line_edges == 1))
}

#[cfg(target_arch = "wasm32")]
impl Guest for Plugin {
    fn execute(entry:String, params:String)->Result<String,PluginError>{
        if entry == "insert" {
            let inserted = commands::run("file.insert_mesh", &json!({
                "path": "grant:mesh/diamond-knurl.obj",
                "name": "Diamond Knurl",
                "units": "mm",
                "origin": false
            }).to_string())?;
            return Ok(json!({
                "inserted": true,
                "mesh": inserted,
                "note": "Separate mesh component with overlap; not fused to the source B-rep."
            }).to_string());
        }
        if entry != "generate" {return Err(invalid("entry",format!("Unknown entry: {entry}")));}
        let p:Value=serde_json::from_str(&params).map_err(|e|invalid("params",e))?;
        let selected=p.get("faces").and_then(Value::as_array).filter(|a|a.len()==1).ok_or_else(||invalid("faces","Select exactly one cylindrical face."))?;
        let item=&selected[0];
        let body=item.get("body").and_then(Value::as_str).ok_or_else(||invalid("faces","Selected face has no body reference."))?;
        let index=item.get("index").and_then(Value::as_u64).ok_or_else(||invalid("faces","Selected face has no index."))?;
        let reply=commands::run("model.faces",&json!({"body":body}).to_string())?;
        let model:Value=serde_json::from_str(&reply).map_err(|e|invalid("faces",e))?;
        let face=model.get("faces").and_then(Value::as_array).and_then(|a|a.iter().find(|f|f.get("index").and_then(Value::as_u64)==Some(index))).ok_or_else(||invalid("faces","Selected face no longer exists."))?;
        if face.get("surface_type").and_then(Value::as_str)!=Some("cylinder") {return Err(invalid("faces","Selected face is not an analytic cylinder."));}
        let kernel_reply=commands::run("inspect.face_kernel_info",&json!({"body":body,"face":index}).to_string())?;
        let kernel_info:Value=serde_json::from_str(&kernel_reply).map_err(|e|invalid("faces",e))?;
        let edge_curves=kernel_info.get("edge_curves").and_then(Value::as_array).ok_or_else(||invalid("faces","Cylinder boundary topology is missing."))?;
        let circle_edges: u64=edge_curves.iter()
            .filter(|edge|edge.get("curve").and_then(Value::as_str)==Some("circle"))
            .filter_map(|edge|edge.get("count").and_then(Value::as_u64)).sum();
        let line_edges: u64=edge_curves.iter()
            .filter(|edge|edge.get("curve").and_then(Value::as_str)==Some("line"))
            .filter_map(|edge|edge.get("count").and_then(Value::as_u64)).sum();
        let loops=kernel_info.get("loops").and_then(Value::as_u64).unwrap_or(0);
        let seam_edges=kernel_info.get("seam_edges").and_then(Value::as_u64).unwrap_or(0);
        if !is_complete_cylinder_boundary(loops, seam_edges, circle_edges, line_edges) {
            return Err(invalid("faces","Select a complete 360-degree cylindrical side face with two circular end boundaries, not a partial cylindrical patch."));
        }
        let cyl=face.get("cylinder").ok_or_else(||invalid("faces","Cylinder data is missing."))?;
        let origin=vec3(&cyl["origin"])?; let axis=vec3(&cyl["axis"])?;
        let radius=cyl["radius"].as_f64().ok_or_else(||invalid("faces","Cylinder radius is missing."))?;
        let centroid=vec3(&face["centroid"])?;
        let sample=vec3(face.get("point").ok_or_else(||invalid("faces","The cylindrical face has no reliable surface sample point."))?)?;
        if item.get("occurrence_path").and_then(Value::as_array).is_some_and(|path| !path.is_empty()) {
            return Err(invalid("faces","Placed assembly occurrences are not supported; edit the source body."));
        }
        let axis_unit=axis.unit();
        let relative=sample.sub(origin);
        let radial=relative.sub(axis_unit.mul(relative.dot(axis_unit))).unit();
        let probe=(radius*1e-4).max(0.01).min(radius*0.05);
        let outside=sample.add(radial.mul(probe));
        let inside=sample.sub(radial.mul(probe));
        let classification=commands::run("inspect.classify_points",&json!({
            "body":body,
            "points":[[outside.0,outside.1,outside.2],[inside.0,inside.1,inside.2]]
        }).to_string())?;
        let classification:Value=serde_json::from_str(&classification).map_err(|e|invalid("faces",e))?;
        let classes=classification.get("results").and_then(Value::as_array).filter(|r|r.len()==2)
            .ok_or_else(||invalid("faces","SolidCraft could not classify the cylindrical face sides."))?;
        if classes[0].get("class").and_then(Value::as_str)!=Some("outside")
            || classes[1].get("class").and_then(Value::as_str)!=Some("inside") {
            return Err(invalid("faces","Only external cylindrical faces are supported. Select a cylinder whose material is inside its radius."));
        }
        let area=face["area"].as_f64().ok_or_else(||invalid("faces","Face area is missing."))?;
        let length=area/(2.0*PI*radius);
        if !length.is_finite() || length<=0.0 {return Err(invalid("faces","Could not determine the cylindrical face length."));}
        let axial_mid=centroid.sub(origin).dot(axis.unit());
        let axis_origin=origin.add(axis.unit().mul(axial_mid));
        let get=|key:&str,default:f64|p.get(key).and_then(Value::as_f64).unwrap_or(default);
        let pitch=get("pitch_mm",1.2); let depth=get("depth_mm",0.25); let angle=get("angle_deg",45.0);
        let margin=get("edge_margin_mm",0.5); let overlap=get("overlap_mm",0.2);
        let obj = generate_obj(axis_origin, axis, radius, length, KnurlSpec {
            pitch, depth, angle_deg: angle, margin, overlap,
        }).map_err(PluginError::from)?;
        files::write_file("mesh","diamond-knurl.obj",obj.as_bytes())?;
        Ok(json!({
            "generated": true,
            "body": body,
            "face_index": index,
            "radius_mm": radius,
            "length_mm": length,
            "pitch_mm": pitch,
            "depth_mm": depth,
            "angle_deg": angle,
            "mesh_path": "mesh/diamond-knurl.obj",
            "next_step": "Run the separate Diamond Knurl — Insert command to add the generated mesh to the design."
        }).to_string())
    }
}
#[cfg(target_arch = "wasm32")]
export!(Plugin);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recognizes_both_full_cylinder_boundary_representations() {
        assert!(is_complete_cylinder_boundary(2, 0, 2, 0));
        assert!(is_complete_cylinder_boundary(1, 1, 2, 1));
    }

    #[test]
    fn rejects_partial_cylindrical_patches() {
        assert!(!is_complete_cylinder_boundary(1, 0, 2, 2));
        assert!(!is_complete_cylinder_boundary(1, 0, 2, 0));
        assert!(!is_complete_cylinder_boundary(2, 0, 2, 1));
    }

    #[test] fn rejects_bad_margin(){assert!(generate_obj(V3(0.0,0.0,0.0), V3(0.0,0.0,1.0), 5.0, 4.0, KnurlSpec { pitch: 1.2, depth: 0.25, angle_deg: 45.0, margin: 2.1, overlap: 0.2 }).is_err());}
    #[test]
    fn creates_a_closed_oriented_manifold() {
        let obj = generate_obj(
            V3(0.0, 0.0, 0.0),
            V3(0.0, 0.0, 1.0),
            5.0,
            4.0,
            KnurlSpec { pitch: 1.2, depth: 0.25, angle_deg: 45.0, margin: 0.2, overlap: 0.2 },
        ).unwrap();
        let mut vertices = 0usize;
        let mut edges: std::collections::HashMap<(usize, usize), (usize, i32)> = std::collections::HashMap::new();
        let mut triangles = 0usize;
        for line in obj.lines() {
            if line.starts_with("v ") {
                let coordinates: Vec<f64> = line.split_whitespace().skip(1)
                    .map(|value| value.parse::<f64>().unwrap())
                    .collect();
                assert_eq!(coordinates.len(), 3);
                assert!(coordinates.iter().all(|value| value.is_finite()));
                vertices += 1;
            } else if line.starts_with("f ") {
                let indices: Vec<usize> = line.split_whitespace().skip(1)
                    .map(|value| value.parse::<usize>().unwrap() - 1)
                    .collect();
                assert_eq!(indices.len(), 3);
                assert!(indices.iter().all(|index| *index < vertices));
                for (a, b) in [(indices[0], indices[1]), (indices[1], indices[2]), (indices[2], indices[0])] {
                    let (key, direction) = if a < b { ((a, b), 1) } else { ((b, a), -1) };
                    let edge = edges.entry(key).or_insert((0, 0));
                    edge.0 += 1;
                    edge.1 += direction;
                }
                triangles += 1;
            }
        }
        assert!(vertices > 0);
        assert!(triangles > 0);
        assert!(edges.values().all(|(uses, direction)| *uses == 2 && *direction == 0),
            "every mesh edge must be shared by two oppositely oriented triangles");
    }
    #[test]
    fn raised_relief_projects_beyond_the_base_radius() {
        let radius = 5.0;
        let length = 4.0;
        let pitch = 1.2;
        let depth = 0.25;
        let obj = generate_obj(
            V3(0.0, 0.0, 0.0),
            V3(0.0, 0.0, 1.0),
            radius,
            length,
            KnurlSpec { pitch, depth, angle_deg: 45.0, margin: 0.2, overlap: 0.2 },
        ).unwrap();
        let vertex_lines: Vec<&str> = obj.lines().filter(|line| line.starts_with("v ")).collect();
        let outer_vertices = vertex_lines.len() / 2;
        let radii: Vec<f64> = vertex_lines.iter()
            .take(outer_vertices)
            .map(|line| {
                let mut values = line.split_whitespace().skip(1).map(|v| v.parse::<f64>().unwrap());
                let x = values.next().unwrap();
                let y = values.next().unwrap();
                (x * x + y * y).sqrt()
            })
            .collect();
        let min = radii.iter().copied().fold(f64::INFINITY, f64::min);
        let max = radii.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(min >= radius - 0.002, "valleys must not sink below the cylinder: {min}");
        assert!(max > radius + depth * 0.5, "raised diamonds must stand proud of the cylinder: {max}");
        assert!(max <= radius + depth + 0.002, "relief must respect the configured height: {max}");
    }

    #[test]
    fn closes_the_helical_pattern_at_the_circumferential_seam() {
        let circumference = 2.0 * PI * 10.0;
        let angle = closed_helix_angle(circumference, 1.2, 45.0).unwrap().to_radians();
        let periods = circumference * angle.sin() / 1.2;
        assert!((periods - periods.round()).abs() < 1e-10);
    }

    #[test]
    fn default_cylinder_mesh_fits_the_host_file_limit() {
        let obj = generate_obj(
            V3(0.0, 0.0, 0.0),
            V3(0.0, 0.0, 1.0),
            10.0,
            20.0,
            KnurlSpec { pitch: 1.2, depth: 0.25, angle_deg: 45.0, margin: 0.5, overlap: 0.2 },
        ).unwrap();
        assert!(obj.len() <= 900_000, "OBJ size {} exceeds the safe host file budget", obj.len());
    }

    #[test] fn enforces_vertex_budget(){assert!(generate_obj(V3(0.0,0.0,0.0), V3(0.0,0.0,1.0), 50.0, 100.0, KnurlSpec { pitch: 0.4, depth: 0.25, angle_deg: 45.0, margin: 0.2, overlap: 0.2 }).is_err());}
}
