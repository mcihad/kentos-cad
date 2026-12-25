"""Speaks kentos.ext_host's lines for an audit rule (crates/native/extension-tools tests): a warning for the first
object of each layer it is given, saying the layer's measured area (`facts.project`)."""
import json, os, sys


def send(m):
    sys.stdout.write(json.dumps(m) + "\n")
    sys.stdout.flush()


hello = json.loads(sys.stdin.readline())
send({"type": "ready", "protocol": 1, "python": "3", "kentos": "0"})
for line in sys.stdin:
    m = json.loads(line)
    if m["type"] == "quit":
        os._exit(0)
    if m["type"] != "invoke":
        continue
    facts = m["facts"]
    areas = {l["id"]: l["area"] for l in facts["project"]["layers"]}
    findings = [{"severity": "warning", "message": "%s: %g" % (l["name"], areas[l["id"]]),
                 "featureId": l["features"][0]["uid"]} for l in facts["layers"]]
    send({"type": "done", "id": m["id"], "ok": True, "result": {"kind": "findings", "findings": findings}})
