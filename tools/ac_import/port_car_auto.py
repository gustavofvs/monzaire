"""Run LibreCorsa's (MIT) port_ac_car.py on the Radical SR3 XXR with an `auto` preset. The car folder given has no
data.acd (it is never read or decrypted); cameras and rev LEDs fall back to the converter's defaults."""
import sys
sys.path.insert(0, sys.argv[1])
import port_ac_car as p
from PIL import ImageFile
ImageFile.MAXBLOCK = 1 << 26
p.PRESETS['sr3-xxr'] = dict(
    title='Radical SR3 XXR', auto=True, materials={}, paint=('body',),
    skip_materials={'RIM_BLUR', 'RIM_BLUR_OPAQUE_A', 'RIM_BLUR_OPAQUE_B'},
    skip_node_prefixes=(), skip_nodes=('COCKPIT_LR',), default_skin='factory_yellow',
    steer_nodes=(), tyre_materials=('twall', 'treads', 'twall inside'), tyre_prefix=None,
    spinning=('DISC_',), windscreen=('light_glass',),
    skin_textures=('body.dds', 'carbon.dds', 'carbon_outline.dds'),
)
sys.argv = [sys.argv[0]] + sys.argv[2:] + ['--car', 'sr3-xxr']
p.main()
