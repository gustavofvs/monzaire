import sys, json
sys.path.insert(0, sys.argv[1]); sys.path.insert(0, sys.argv[2])
import port_ac_bank as p
cmd, bank = sys.argv[3], sys.argv[4]
if cmd == "list":
    for s in p.list_bank_samples(bank): print(s)
else:
    print(json.dumps(p.inspect_fmod_pmlb(bank), indent=1))
