// One 16x16 workgroup computes 32x32 outputs, four per invocation.
struct Shape { m: u32, k: u32, n: u32, pad: u32 }
@group(0) @binding(0) var<storage, read> a: array<f32>;
@group(0) @binding(1) var<storage, read> b: array<f32>;
@group(0) @binding(2) var<storage, read_write> c: array<f32>;
@group(0) @binding(3) var<uniform> dims: Shape;
var<workgroup> lhs: array<array<f32,16>,32>;
var<workgroup> rhs: array<array<f32,32>,16>;

@compute @workgroup_size(16,16)
fn main(@builtin(local_invocation_id) id: vec3<u32>,
        @builtin(workgroup_id) group: vec3<u32>) {
    let row = group.y * 32u + id.y;
    let col = group.x * 32u + id.x;
    var acc = vec4<f32>(0.0);
    for (var base = 0u; base < dims.k; base += 16u) {
        for (var i = 0u; i <= 16u; i += 16u) {
            var av = 0.0;
            var bv = 0.0;
            if row+i < dims.m && base+id.x < dims.k {
                av = a[(row+i)*dims.k + base+id.x];
            }
            if col+i < dims.n && base+id.y < dims.k {
                bv = b[(base+id.y)*dims.n + col+i];
            }
            lhs[id.y+i][id.x] = av;
            rhs[id.y][id.x+i] = bv;
        }
        workgroupBarrier();
        for (var p = 0u; p < 16u; p++) {
            let x = vec2<f32>(lhs[id.y][p], lhs[id.y+16u][p]);
            let y = vec2<f32>(rhs[p][id.x], rhs[p][id.x+16u]);
            acc += x.xxyy * y.xyxy;
        }
        workgroupBarrier();
    }
    if row < dims.m && col < dims.n { c[row*dims.n+col] = acc.x; }
    if row < dims.m && col+16u < dims.n { c[row*dims.n+col+16u] = acc.y; }
    if row+16u < dims.m && col < dims.n { c[(row+16u)*dims.n+col] = acc.z; }
    if row+16u < dims.m && col+16u < dims.n { c[(row+16u)*dims.n+col+16u] = acc.w; }
}
