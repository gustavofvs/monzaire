"""Port a Sketchfab car GLB you may use (for example Creative Commons) into Monzaire's CAR rig, for personal use.

usage: port_sketchfab_car.py <src.glb> <out.glb> --tyre MAT[,MAT] [--rim MAT,...] [--steer MAT|node:NAME,...]
                       [--drop MAT,...] [--flip-front] [--title TEXT] [--credit TEXT]

Finds the four tyres (material names), takes the two closest pairs as axles, turns the car so it points +Z with
+X left and +Y up, puts the floor at y = 0 and the middle of the four wheels at x = z = 0. The front axle is the one
nearer the steering wheel (or flip with --flip-front). Rims (and anything named in --rim) spin with their wheel.
"""
import argparse
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sketchfab_glb import (CORNER_ORDER, GlbWriter, SourceGlb, copy_and_downscale_materials, local_matrix,
                                make_steer_frame, subset_prim, transform_prim)


def kmeans4(pts):
    # Farthest-point seeding, then Lloyd iterations
    c = [pts[0]]
    for _ in range(3):
        d = np.min([np.linalg.norm(pts - x, axis=1) for x in c], axis=0)
        c.append(pts[d.argmax()])
    c = np.array(c)
    for _ in range(30):
        lab = np.argmin([np.linalg.norm(pts - x, axis=1) for x in c], axis=0)
        c = np.array([pts[lab == k].mean(0) for k in range(4)])
    return c, lab


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('src')
    ap.add_argument('dst')
    ap.add_argument('--tyre', required=True)
    ap.add_argument('--rim', default='')
    ap.add_argument('--steer', default='')
    ap.add_argument('--drop', default='')
    ap.add_argument('--drop-node', default='', help='drop nodes whose name contains any of these')
    ap.add_argument('--flip-front', action='store_true')
    ap.add_argument('--title', default='')
    ap.add_argument('--credit', default='')
    ap.add_argument('--tex', type=int, default=2048)
    ap.add_argument('--scale', type=float, default=1.0)
    ap.add_argument('--glass', default='', help='materials to make clear tinted glass')
    ap.add_argument('--nose', default='', help='nose camera x,y,z')
    ap.add_argument('--pivot', default='', help='steering pivot x,y,z when the model has no wheel')
    ap.add_argument('--forward', default='', help='source forward direction as x,z')
    a = ap.parse_args()
    split = lambda s: [x for x in s.split(',') if x]
    tyre_m, rim_m, drop_m = set(split(a.tyre)), set(split(a.rim)), set(split(a.drop))
    steer_m = {x for x in split(a.steer) if not x.startswith('node:')}
    steer_n = {x[5:] for x in split(a.steer) if x.startswith('node:')}

    src = SourceGlb(a.src)
    nodes, mats = src.j['nodes'], src.j['materials']
    W, parent = {}, {}

    def walk(i, P):
        W[i] = P @ local_matrix(nodes[i])
        for c in nodes[i].get('children', []):
            parent[c] = i
            walk(c, W[i])

    S0 = np.diag([a.scale, a.scale, a.scale, 1.0])
    for r in src.j['scenes'][0]['nodes']:
        walk(r, S0)

    def under_steer_node(i):
        while i is not None:
            if any(k in nodes[i].get('name', '') for k in steer_n):
                return True
            i = parent.get(i)
        return False

    prims = []  # (node index, prim, material name)
    for i in W:
        if 'mesh' not in nodes[i]:
            continue
        if any(k in nodes[i].get('name', '') for k in split(a.drop_node)):
            continue
        for p in src.j['meshes'][nodes[i]['mesh']]['primitives']:
            mn = mats[p['material']].get('name', '') if 'material' in p else ''
            if mn in drop_m:
                continue
            prims.append((i, p, mn))

    # Tyres in the source frame -> four clusters
    tp = []
    for i, p, mn in prims:
        if mn in tyre_m:
            pos, _, _, _, tris = transform_prim(src, p, W[i])
            tp.append(pos[tris].mean(1))
    tp = np.vstack(tp)
    up = np.array([0.0, 1.0, 0.0])
    cen, lab = kmeans4(tp[:, [0, 2]])
    cen3 = np.array([[c[0], 0.0, c[1]] for c in cen])
    pairs = sorted(((np.linalg.norm(cen[i] - cen[j]), i, j) for i in range(4) for j in range(i + 1, 4)))
    ax1 = pairs[0][1:]
    ax2 = tuple(k for k in range(4) if k not in ax1)
    m1, m2 = cen3[list(ax1)].mean(0), cen3[list(ax2)].mean(0)

    steer_pts = []
    for i, p, mn in prims:
        if mn in steer_m or under_steer_node(i):
            pos, _, _, _, tris = transform_prim(src, p, W[i])
            steer_pts.append(pos)
    steer_pts = np.vstack(steer_pts) if steer_pts else None
    if steer_pts is not None:
        sc = steer_pts.mean(0)
        front = m1 if np.linalg.norm(sc - m1) < np.linalg.norm(sc - m2) else m2
    else:
        front = m1
    rear = m2 if front is m1 else m1
    if a.forward:
        fx, fz = map(float, a.forward.split(','))
        if np.dot(front - rear, [fx, 0, fz]) < 0:
            front, rear = rear, front
    if a.flip_front:
        front, rear = rear, front
    fwd = front - rear
    fwd[1] = 0
    fwd /= np.linalg.norm(fwd)
    left = np.cross(up, fwd)
    R = np.eye(4)
    R[0, :3], R[1, :3], R[2, :3] = left, up, fwd
    mid = 0.5 * (front + rear)
    T = np.eye(4)
    T[:3, 3] = -mid
    M = R @ T
    floor = min((M[:3, :3] @ x + M[:3, 3])[1] for x in tp) if False else None
    for i in W:
        W[i] = M @ W[i]
    # Floor from the tyres
    ys = []
    for i, p, mn in prims:
        if mn in tyre_m:
            pos, _, _, _, _ = transform_prim(src, p, W[i])
            ys.append(pos[:, 1].min())
    Y = np.eye(4)
    Y[1, 3] = -min(ys)
    for i in W:
        W[i] = Y @ W[i]
    if steer_pts is not None:
        steer_pts = (Y @ M @ np.c_[steer_pts, np.ones(len(steer_pts))].T).T[:, :3]

    writer = GlbWriter(use_quantization=False)
    copy_and_downscale_materials(src, writer, max_base_tex=a.tex, max_aux_tex=a.tex // 2, jpeg_quality=88)
    for k, m in enumerate(writer.j['materials']):
        if mats[k].get('name', '') in set(split(a.glass)):
            m.pop('extensions', None)
            m['pbrMetallicRoughness'] = {'baseColorFactor': [0.04, 0.05, 0.06, 0.28], 'metallicFactor': 0.0, 'roughnessFactor': 0.05}
            m['alphaMode'] = 'BLEND'
            m['doubleSided'] = True
            m.pop('normalTexture', None); m.pop('occlusionTexture', None); m.pop('emissiveTexture', None)

    if steer_pts is not None:
        pivot = 0.5 * (steer_pts.min(0) + steer_pts.max(0))
        axis = np.linalg.svd(steer_pts - steer_pts.mean(0), full_matrices=False)[2][2]
        if axis[2] < 0:
            axis = -axis
    else:
        pivot = np.array([float(v) for v in a.pivot.split(',')]) if a.pivot else np.array([0.35, 0.7, 0.3])
        axis = np.array([0.0, -0.25, 1.0])
    axis = axis / np.linalg.norm(axis)
    M_steer = make_steer_frame(pivot, axis)

    def corner_of(c):
        return ('L' if c[0] > 0 else 'R'), ('F' if c[2] > 0 else 'R')

    def corner_name(lr, fr):
        return {('R', 'F'): 'RF', ('L', 'F'): 'LF', ('R', 'R'): 'RR', ('L', 'R'): 'LR'}[(lr, fr)]

    tyres = {c: [] for c in CORNER_ORDER}
    rims = {c: [] for c in CORNER_ORDER}
    body, steer = [], []
    for i, p, mn in prims:
        pos, nrm, uv0, uv1, tris = transform_prim(src, p, W[i])
        mi = p['material']
        cent = pos[tris].mean(1)
        if mn in tyre_m or mn in rim_m:
            dest = tyres if mn in tyre_m else rims
            for c in CORNER_ORDER:
                want_l, want_f = c[1] == 'L' if c[0] in 'RL' and c[1] in 'FR' else None, None
                lr = cent[:, 0] > 0 if c in ('LF', 'LR') else cent[:, 0] <= 0
                fr = cent[:, 2] > 0 if c in ('LF', 'RF') else cent[:, 2] <= 0
                m = lr & fr
                if m.any():
                    dest[c].append((mi, subset_prim(pos, nrm, uv0, uv1, tris, m)))
        elif mn in steer_m or under_steer_node(i):
            ps = (pos - pivot) @ M_steer[:3, :3]
            ns = nrm @ M_steer[:3, :3]
            steer.append(writer.add_mesh_node(f'STEER_{len(steer)}', [writer.add_primitive(ps, ns, uv0, tris, mi, uv1=uv1, quantize=False)]))
        else:
            body.append(writer.add_mesh_node(f'BODY_{len(body)}', [writer.add_primitive(pos, nrm, uv0, tris, mi, uv1=uv1, quantize=False)]))

    wheel_nodes, centres, radius, half = [], {}, {}, {}
    for c in CORNER_ORDER:
        allp = np.vstack([sp[0] for _, sp in tyres[c]])
        centre = 0.5 * (allp.min(0) + allp.max(0))
        centres[f'WHEEL_{c}'] = [float(v) for v in centre]
        radius[c] = float(np.hypot(allp[:, 1] - centre[1], allp[:, 2] - centre[2]).max())
        half[c] = float(0.5 * (allp[:, 0].max() - allp[:, 0].min()))
        rim_kids = [writer.add_mesh_node(f'WHEEL_{c}_RIM_{k}', [writer.add_primitive(sp[0] - centre, sp[1], sp[2], sp[4], mi, quantize=False)])
                    for k, (mi, sp) in enumerate(rims[c])]
        tyre_kids = [writer.add_mesh_node(f'WHEEL_{c}_TYRE_{k}', [writer.add_primitive(sp[0] - centre, sp[1], sp[2], sp[4], mi, quantize=False)])
                     for k, (mi, sp) in enumerate(tyres[c])]
        rim = writer.add_node(f'WHEEL_{c}_RIM', children=rim_kids)
        tyre = writer.add_node(f'WHEEL_{c}_TYRE', children=tyre_kids)
        wheel_nodes.append(writer.add_node(f'WHEEL_{c}', children=[rim, tyre], translation=centre))

    lf, rf, lr_, rr = (centres[f'WHEEL_{c}'] for c in ('LF', 'RF', 'LR', 'RR'))
    px = round(float(pivot[0]), 3)
    extras = {
        'wheelCentres': centres,
        'tyreRadius': radius,
        'tyreHalfWidth': half,
        'wheelbaseM': float(lf[2] - lr_[2]),
        'trackWidthM': {'front': float(lf[0] - rf[0]), 'rear': float(lr_[0] - rr[0])},
        'steer': {'pivot': [float(v) for v in pivot], 'columnAxis': [float(v) for v in axis]},
        'cameras': {
            'cockpit': {'pos': [px, round(float(pivot[1]) + 0.3, 3), round(float(pivot[2]) - 0.45, 3)], 'pitchDeg': -4, 'fov': 60},
            'tcam': {'pos': [0.0, 1.38, -0.35], 'pitchDeg': -7, 'fov': 58},
            'dash': {'pos': [px, round(float(pivot[1]) + 0.18, 3), round(float(pivot[2]) + 0.05, 3)], 'pitchDeg': -3, 'fov': 58},
            'bumper': {'pos': [float(v) for v in a.nose.split(',')] if a.nose else [0.0, 0.92, 0.90], 'pitchDeg': -3, 'fov': 60},
            'nearChase': {'pos': [0.0, 1.85, -5.2], 'pitchDeg': -10, 'fov': 60},
            'farChase': {'pos': [0.0, 2.35, -7.2], 'pitchDeg': -10, 'fov': 60},
        },
        'source': {'title': a.title, 'credit': a.credit, 'converted': 'tools/port_sketchfab_car.py'},
    }
    root = writer.add_node('CAR', children=[writer.add_node('BODY', children=body),
                                            writer.add_node('STEER', children=steer, matrix=M_steer), *wheel_nodes],
                           extras=extras)
    writer.j['scenes'][0]['nodes'] = [root]
    writer.save(a.dst)
    print(f'wrote {a.dst} ({os.path.getsize(a.dst) / 1e6:.1f} MB) body {len(body)} steer {len(steer)}')
    print('  wheelbase %.3f track F %.3f R %.3f radius %s' % (extras['wheelbaseM'], extras['trackWidthM']['front'],
                                                              extras['trackWidthM']['rear'],
                                                              {k: round(v, 3) for k, v in radius.items()}))
    print('  steer pivot', np.round(pivot, 3), 'axis', np.round(axis, 3))


if __name__ == '__main__':
    with np.errstate(all='ignore'):
        main()
