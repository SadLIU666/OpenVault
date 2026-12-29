#!/usr/bin/env python3
"""死链巡检：对 catalog 全部资产 URL 做 Range bytes=0-0 可达检查，
输出 tools/dead_links_report.json（失效清单+状态码）。官网直链款同样巡检快照链接。
用法：python3 tools/check_dead_links.py [--workers=8]
"""
import json, os, sys
from concurrent.futures import ThreadPoolExecutor
import requests

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def check(app):
    url = app.get("asset", {}).get("url", "")
    last = ""
    for _ in range(2):
        try:
            r = requests.get(url, headers={"Range": "bytes=0-0",
                             "User-Agent": "open-source-store-deadlink/1.0"},
                             timeout=45, stream=True)
            code = r.status_code
            r.close()
            if code in (200, 206):
                return {"id": app["id"], "ok": True, "status": code, "url": url}
            last = f"HTTP {code}"
            if code in (404, 410):
                break
        except Exception as e:
            last = str(e)[:100]
    return {"id": app["id"], "ok": False, "status": last, "url": url}

def main():
    workers = 8
    for a in sys.argv:
        if a.startswith("--workers="):
            workers = int(a.split("=")[1])
    catalog = json.load(open(os.path.join(ROOT, "src", "catalog.json"), encoding="utf-8"))
    apps = catalog.get("apps", [])
    with ThreadPoolExecutor(max_workers=workers) as ex:
        results = list(ex.map(check, apps))
    dead = [r for r in results if not r["ok"]]
    report = {"total": len(apps), "ok": len(apps) - len(dead), "dead": dead}
    out = os.path.join(ROOT, "tools", "dead_links_report.json")
    json.dump(report, open(out, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(f"巡检 {len(apps)} 款：可用 {report['ok']}，失效 {len(dead)}")
    for d in dead:
        print("DEAD", d["id"], d["status"], d["url"])
    return 0 if not dead else 1

if __name__ == "__main__":
    sys.exit(main())
