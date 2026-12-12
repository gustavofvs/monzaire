"""GLB helpers for porting Sketchfab car models into Monzaire's CAR rig.

Adapted from the MIT-licensed upstream's scripts/cars/port_sketchfab_gt3.py (commit 70b4bf7fb; notice in LICENSE), with the
model-specific porters removed and every attribute written as plain float32 with 32-bit indices, which Bevy reads.
"""
import io
import json
import os
import struct
import sys

import numpy as np
from PIL import Image

CORNER_ORDER = ('RF', 'LF', 'RR', 'LR')


def local_matrix(n):
    if 'matrix' in n:
        return np.array(n['matrix'], dtype=np.float64).reshape(4, 4).T
    T = np.eye(4, dtype=np.float64)
    if 'translation' in n:
        T[:3, 3] = n['translation']
    R = np.eye(4, dtype=np.float64)
    if 'rotation' in n:
        x, y, z, w = n['rotation']
        R[:3, :3] = [
            [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
        ]
    S = np.eye(4, dtype=np.float64)
    if 'scale' in n:
        S[0, 0], S[1, 1], S[2, 2] = n['scale']
    return T @ R @ S


def to_gltf_matrix(m):
    return [float(v) for v in m.T.ravel()]


class SourceGlb:
    """Minimal GLB reader for extracting accessors, images, and materials."""

    COMP_DTYPE = {
        5120: np.int8,
        5121: np.uint8,
        5122: np.int16,
        5123: np.uint16,
        5125: np.uint32,
        5126: np.float32,
    }
    TYPE_COUNT = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}

    def __init__(self, path):
        with open(path, 'rb') as f:
            data = f.read()
        magic, version, _ = struct.unpack_from('<III', data, 0)
        assert magic == 0x46546C67 and version == 2, f'Not a glTF 2.0 GLB: {path}'
        jlen, jtype = struct.unpack_from('<II', data, 12)
        assert jtype == 0x4E4F534A
        self.j = json.loads(data[20:20 + jlen])
        blen, btype = struct.unpack_from('<II', data, 20 + jlen)
        assert btype == 0x004E4942
        self.bin = memoryview(data)[28 + jlen:28 + jlen + blen]

    def accessor(self, idx):
        acc = self.j['accessors'][idx]
        bv = self.j['bufferViews'][acc['bufferView']]
        dtype = self.COMP_DTYPE[acc['componentType']]
        ncomp = self.TYPE_COUNT[acc['type']]
        count = acc['count']
        base = bv.get('byteOffset', 0) + acc.get('byteOffset', 0)
        stride = bv.get('byteStride')
        item_bytes = np.dtype(dtype).itemsize * ncomp
        if not stride or stride == item_bytes:
            arr = np.frombuffer(self.bin, dtype=dtype, count=count * ncomp, offset=base)
            return arr.reshape(count, ncomp).copy() if ncomp > 1 else arr.copy()
        out = np.empty((count, ncomp), dtype=dtype)
        for i in range(count):
            out[i] = np.frombuffer(self.bin, dtype=dtype, count=ncomp, offset=base + i * stride)
        return out if ncomp > 1 else out.ravel()

    def view_bytes(self, bv_idx):
        bv = self.j['bufferViews'][bv_idx]
        off = bv.get('byteOffset', 0)
        return bytes(self.bin[off:off + bv['byteLength']])


class GlbWriter:
    """Builds a clean glTF 2.0 binary with optional KHR_mesh_quantization for compact normals/UVs."""

    def __init__(self, use_quantization=False):
        self.use_quantization = use_quantization
        self.j = {
            'asset': {'version': '2.0', 'generator': 'scripts/cars/port_sketchfab_gt3.py'},
            'scenes': [{'name': 'CAR', 'nodes': []}],
            'scene': 0,
            'nodes': [],
            'meshes': [],
            'materials': [],
            'textures': [],
            'images': [],
            'samplers': [],
            'accessors': [],
            'bufferViews': [],
            'buffers': [{'byteLength': 0}],
        }
        if use_quantization:
            self.j['extensionsUsed'] = ['KHR_mesh_quantization']
            self.j['extensionsRequired'] = ['KHR_mesh_quantization']
        self.bin = bytearray()

    def add_view(self, payload, target=None, byte_stride=None):
        while len(self.bin) % 4:
            self.bin.append(0)
        bv = {'buffer': 0, 'byteOffset': len(self.bin), 'byteLength': len(payload)}
        if target is not None:
            bv['target'] = target
        if byte_stride is not None:
            bv['byteStride'] = byte_stride
        self.bin.extend(payload)
        self.j['bufferViews'].append(bv)
        return len(self.j['bufferViews']) - 1

    def add_accessor(self, arr, kind, comp, target=None, normalized=False, byte_stride=None, with_bounds=False):
        bv_idx = self.add_view(arr.tobytes(), target=target, byte_stride=byte_stride)
        acc = {
            'bufferView': bv_idx,
            'componentType': comp,
            'count': int(len(arr)),
            'type': kind,
        }
        if normalized:
            acc['normalized'] = True
        if with_bounds:
            acc['min'] = [float(x) for x in arr.min(0)]
            acc['max'] = [float(x) for x in arr.max(0)]
        self.j['accessors'].append(acc)
        return len(self.j['accessors']) - 1

    def add_primitive(self, pos, nrm, uv0, indices, mat_idx, uv1=None, quantize=False):
        pos = np.ascontiguousarray(pos, dtype=np.float32)
        nrm = np.ascontiguousarray(nrm, dtype=np.float32)
        norms = np.linalg.norm(nrm, axis=1, keepdims=True)
        nrm = np.where(norms > 1e-8, nrm / np.maximum(norms, 1e-8), np.array([0.0, 1.0, 0.0], dtype=np.float32))

        attrs = {
            'POSITION': self.add_accessor(pos, 'VEC3', 5126, target=34962, with_bounds=True),
        }
        if quantize and self.use_quantization:
            # 4-byte aligned int8 normalized normals (KHR_mesh_quantization)
            nrm_i8 = np.zeros((len(nrm), 4), dtype=np.int8)
            nrm_i8[:, :3] = np.clip(np.round(nrm * 127.0), -127, 127).astype(np.int8)
            attrs['NORMAL'] = self.add_accessor(
                nrm_i8, 'VEC3', 5120, target=34962, normalized=True, byte_stride=4
            )
        else:
            attrs['NORMAL'] = self.add_accessor(nrm, 'VEC3', 5126, target=34962)

        if uv0 is not None:
            uv0 = np.ascontiguousarray(uv0, dtype=np.float32)
            if quantize and self.use_quantization and uv0.min() >= 0.0 and uv0.max() <= 1.0:
                uv0_u16 = np.clip(np.round(uv0 * 65535.0), 0, 65535).astype(np.uint16)
                attrs['TEXCOORD_0'] = self.add_accessor(uv0_u16, 'VEC2', 5123, target=34962, normalized=True)
            else:
                attrs['TEXCOORD_0'] = self.add_accessor(uv0, 'VEC2', 5126, target=34962)

        if uv1 is not None:
            uv1 = np.ascontiguousarray(uv1, dtype=np.float32)
            if quantize and self.use_quantization and uv1.min() >= 0.0 and uv1.max() <= 1.0:
                uv1_u16 = np.clip(np.round(uv1 * 65535.0), 0, 65535).astype(np.uint16)
                attrs['TEXCOORD_1'] = self.add_accessor(uv1_u16, 'VEC2', 5123, target=34962, normalized=True)
            else:
                attrs['TEXCOORD_1'] = self.add_accessor(uv1, 'VEC2', 5126, target=34962)

        idx_flat = np.ascontiguousarray(indices.ravel())
        if False:
            idx_arr = idx_flat.astype(np.uint16)
            idx_acc = self.add_accessor(idx_arr, 'SCALAR', 5123, target=34963)
        else:
            idx_arr = idx_flat.astype(np.uint32)
            idx_acc = self.add_accessor(idx_arr, 'SCALAR', 5125, target=34963)

        return {'attributes': attrs, 'indices': idx_acc, 'material': mat_idx}

    def add_mesh_node(self, name, prims, matrix=None, translation=None):
        mesh_idx = len(self.j['meshes'])
        self.j['meshes'].append({'name': name, 'primitives': prims})
        node = {'name': name, 'mesh': mesh_idx}
        if matrix is not None:
            node['matrix'] = to_gltf_matrix(matrix)
        if translation is not None:
            node['translation'] = [float(v) for v in translation]
        self.j['nodes'].append(node)
        return len(self.j['nodes']) - 1

    def add_node(self, name, children=(), matrix=None, translation=None, extras=None):
        node = {'name': name}
        if children:
            node['children'] = list(children)
        if matrix is not None:
            node['matrix'] = to_gltf_matrix(matrix)
        if translation is not None:
            node['translation'] = [float(v) for v in translation]
        if extras is not None:
            node['extras'] = extras
        self.j['nodes'].append(node)
        return len(self.j['nodes']) - 1

    def save(self, path):
        os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
        while len(self.bin) % 4:
            self.bin.append(0)
        self.j['buffers'][0]['byteLength'] = len(self.bin)
        js = json.dumps(self.j, separators=(',', ':')).encode('utf-8')
        js += b' ' * (-len(js) % 4)
        total_len = 12 + 8 + len(js) + 8 + len(self.bin)
        with open(path, 'wb') as f:
            f.write(struct.pack('<III', 0x46546C67, 2, total_len))
            f.write(struct.pack('<II', len(js), 0x4E4F534A))
            f.write(js)
            f.write(struct.pack('<II', len(self.bin), 0x004E4942))
            f.write(self.bin)


def transform_prim(src, prim, M_world, need_uv1=False):
    """Read primitive attributes and transform positions/normals by 4x4 matrix M_world."""
    pos = src.accessor(prim['attributes']['POSITION']).astype(np.float64)
    nrm = src.accessor(prim['attributes']['NORMAL']).astype(np.float64)
    uv0 = src.accessor(prim['attributes']['TEXCOORD_0']).astype(np.float32) if 'TEXCOORD_0' in prim['attributes'] else None
    uv1 = (
        src.accessor(prim['attributes']['TEXCOORD_1']).astype(np.float32)
        if need_uv1 and 'TEXCOORD_1' in prim['attributes']
        else None
    )
    tris = src.accessor(prim['indices']).ravel().reshape(-1, 3).astype(np.uint32)

    R = M_world[:3, :3]
    t = M_world[:3, 3]
    pos_w = np.einsum('ij,kj->ik', pos, R) + t
    R_nrm = np.linalg.inv(R).T
    nrm_w = np.einsum('ij,kj->ik', nrm, R_nrm)
    if np.linalg.det(R) < 0:
        tris = tris[:, ::-1]
    return pos_w, nrm_w, uv0, uv1, tris


def subset_prim(pos, nrm, uv0, uv1, tris, tri_mask):
    """Extract a triangle subset and compact its vertex arrays."""
    sub_tris = tris[tri_mask]
    used_verts, new_indices = np.unique(sub_tris.ravel(), return_inverse=True)
    sub_pos = pos[used_verts]
    sub_nrm = nrm[used_verts]
    sub_uv0 = uv0[used_verts] if uv0 is not None else None
    sub_uv1 = uv1[used_verts] if uv1 is not None else None
    return sub_pos, sub_nrm, sub_uv0, sub_uv1, new_indices.reshape(-1, 3)


def make_steer_frame(pivot, column_axis):
    """Build 4x4 STEER node matrix with local +Z along column_axis (into the dash) and local +X horizontal."""
    z_axis = np.array(column_axis, dtype=np.float64)
    z_axis /= np.linalg.norm(z_axis)
    x_axis = np.array([1.0, 0.0, 0.0], dtype=np.float64)
    x_axis -= np.dot(x_axis, z_axis) * z_axis
    x_axis /= np.linalg.norm(x_axis)
    y_axis = np.cross(z_axis, x_axis)
    M = np.eye(4, dtype=np.float64)
    M[:3, 0] = x_axis
    M[:3, 1] = y_axis
    M[:3, 2] = z_axis
    M[:3, 3] = pivot
    return M


def copy_and_downscale_materials(src, writer, max_base_tex, max_aux_tex, jpeg_quality=88):
    """Copy materials, textures, samplers, and downscaled images into writer."""
    writer.j['samplers'] = src.j.get(
        'samplers', [{'magFilter': 9729, 'minFilter': 9987, 'wrapS': 10497, 'wrapT': 10497}]
    )

    # Identify which images are used as baseColor/emissive vs normal/metallicRoughness/occlusion,
    # and which images are referenced by BLEND/MASK materials that require an alpha channel.
    base_images = set()
    primary_images = set()
    alpha_images = set()
    used_tex_indices = set()
    textures = src.j.get('textures', [])
    PRIMARY_KEYWORDS = ('Livery', 'paint', 'Exterior', 'Cockpit', 'Steering', 'Tyre', 'Tire', 'Rim', 'Hub')

    def mark_tex(tinfo, is_base=False, is_primary=False, needs_alpha=False):
        if not tinfo:
            return
        ti = tinfo['index']
        used_tex_indices.add(ti)
        img_idx = textures[ti]['source']
        if is_base:
            base_images.add(img_idx)
        if is_primary:
            primary_images.add(img_idx)
        if needs_alpha:
            alpha_images.add(img_idx)

    cleaned_materials = []
    for m in src.j.get('materials', []):
        m = json.loads(json.dumps(m))
        name = m.get('name', '')
        ext = m.get('extensions', {})
        if 'KHR_materials_transmission' in ext:
            del ext['KHR_materials_transmission']
            pbr = m.setdefault('pbrMetallicRoughness', {})
            col = pbr.get('baseColorFactor', [1.0, 1.0, 1.0, 1.0])
            pbr['baseColorFactor'] = col[:3] + [0.35]
            m['alphaMode'] = 'BLEND'
        if not ext:
            m.pop('extensions', None)

        if name in ('glassMAT_Glass1',):
            pbr = m.setdefault('pbrMetallicRoughness', {})
            col = pbr.get('baseColorFactor', [1.0, 1.0, 1.0, 1.0])
            pbr['baseColorFactor'] = col[:3] + [0.35]
            m['alphaMode'] = 'BLEND'
        elif name == 'WorldGridMaterial':
            # Mirror glass surface
            m['pbrMetallicRoughness'] = {
                'baseColorFactor': [0.9, 0.92, 0.95, 1.0],
                'metallicFactor': 1.0,
                'roughnessFactor': 0.05,
            }

        alpha_mode = m.get('alphaMode', 'OPAQUE')
        needs_alpha = alpha_mode in ('BLEND', 'MASK')
        is_primary = any(k.lower() in name.lower() for k in PRIMARY_KEYWORDS)
        pbr = m.get('pbrMetallicRoughness', {})
        mark_tex(pbr.get('baseColorTexture'), is_base=True, is_primary=is_primary, needs_alpha=needs_alpha)
        mark_tex(pbr.get('metallicRoughnessTexture'), is_base=False)
        mark_tex(m.get('normalTexture'), is_base=False)
        mark_tex(m.get('occlusionTexture'), is_base=False)
        mark_tex(m.get('emissiveTexture'), is_base=True, is_primary=is_primary)
        for ext_val in m.get('extensions', {}).values():
            if isinstance(ext_val, dict):
                for k, v in ext_val.items():
                    if k.endswith('Texture') and isinstance(v, dict):
                        mark_tex(v, is_base=False)
        cleaned_materials.append(m)

    # Re-encode only referenced images and remap texture indices
    old_to_new_img = {}
    for ti in sorted(used_tex_indices):
        img_idx = textures[ti]['source']
        if img_idx in old_to_new_img:
            continue
        img_def = src.j['images'][img_idx]
        raw = src.view_bytes(img_def['bufferView'])
        im = Image.open(io.BytesIO(raw))
        im.load()

        if img_idx in primary_images:
            max_dim = max_base_tex
        elif img_idx in base_images:
            max_dim = max_aux_tex
        else:
            max_dim = min(max_aux_tex, 256)
        if max(im.size) > max_dim:
            scale = max_dim / max(im.size)
            new_size = (max(1, int(round(im.width * scale))), max(1, int(round(im.height * scale))))
            im = im.resize(new_size, Image.LANCZOS)

        has_alpha = img_idx in alpha_images and im.mode in ('RGBA', 'LA', 'PA')
        if has_alpha:
            rgba = im.convert('RGBA')
            alpha_min = np.asarray(rgba)[..., 3].min()
            if alpha_min == 255:
                has_alpha = False

        buf = io.BytesIO()
        if has_alpha:
            im.convert('RGBA').save(buf, format='PNG', optimize=True)
            mime = 'image/png'
        else:
            im.convert('RGB').save(buf, format='JPEG', quality=jpeg_quality, optimize=True)
            mime = 'image/jpeg'

        bv_idx = writer.add_view(buf.getvalue())
        new_img_idx = len(writer.j['images'])
        writer.j['images'].append({
            'name': img_def.get('name', f'image_{new_img_idx}'),
            'bufferView': bv_idx,
            'mimeType': mime,
        })
        old_to_new_img[img_idx] = new_img_idx

    old_to_new_tex = {}
    for ti in sorted(used_tex_indices):
        tdef = dict(textures[ti])
        tdef['source'] = old_to_new_img[tdef['source']]
        new_ti = len(writer.j['textures'])
        writer.j['textures'].append(tdef)
        old_to_new_tex[ti] = new_ti

    def remap_tex(tinfo):
        if isinstance(tinfo, dict) and 'index' in tinfo:
            tinfo['index'] = old_to_new_tex[tinfo['index']]

    for m in cleaned_materials:
        pbr = m.get('pbrMetallicRoughness', {})
        remap_tex(pbr.get('baseColorTexture'))
        remap_tex(pbr.get('metallicRoughnessTexture'))
        remap_tex(m.get('normalTexture'))
        remap_tex(m.get('occlusionTexture'))
        remap_tex(m.get('emissiveTexture'))
        for ext_val in m.get('extensions', {}).values():
            if isinstance(ext_val, dict):
                for k, v in ext_val.items():
                    if k.endswith('Texture'):
                        remap_tex(v)
        writer.j['materials'].append(m)


