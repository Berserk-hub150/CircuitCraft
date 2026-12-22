"""Browser and native interoperability checks. Requires Playwright and ngspice."""
import csv
import json
import math
import os
from pathlib import Path
import subprocess
import tempfile

from playwright.sync_api import sync_playwright


def main():
    cli = os.getenv("CIRCUITCRAFT_CLI", "target/debug/circuitcraft-cli")
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        page = browser.new_page(viewport={"width": 1380, "height": 900})
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("dialog", lambda d: d.accept())
        page.goto(Path("web/CircuitCraft.html").resolve().as_uri())
        page.set_default_timeout(5000)
        if os.getenv("WEB_CAPTURE"):
            page.screenshot(path="/tmp/work.png", full_page=True)
        for width in [1380, 390]:
            page.set_viewport_size({"width": width, "height": 900})
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.set_viewport_size({"width": 1380, "height": 900})
        for kind in ["low", "high", "rlc", "divider"]:
            page.select_option("#template", kind)
            page.click("#build")
            assert not errors, errors
            with page.expect_download() as downloaded:
                page.click("#save")
            project = Path(tmp) / (kind + ".cforge")
            downloaded.value.save_as(project)
            original = page.evaluate("project")
            page.click("#new")
            page.set_input_files("#file", project)
            page.wait_for_function("project.parts.length > 0")
            assert original == page.evaluate("project")
            for mode in ["dc", "ac"]:
                page.select_option("#mode", mode)
                page.click("#run")
                data = page.evaluate("results")
                assert data, page.inner_text("#notice")
                outfile = Path(tmp) / "output.csv"
                subprocess.run([cli, "simulate", str(project), "op" if mode == "dc" else "ac",
                                str(outfile), "--start", "1", "--stop", "100k", "--points", "60"], check=True)
                with outfile.open() as src:
                    records = list(csv.DictReader(src))
                assert len(records) == len(data["rows"])
                for record, row in zip(records, data["rows"]):
                    for i, name in enumerate(data["names"]):
                        key = "v(" + name.lower() + ")"
                        if mode == "ac":
                            expected = float(record[key + " magnitude"])
                            measured = 10 ** (row[i + 1] / 20)
                        else:
                            expected = float(record[key])
                            measured = row[i + 1]
                        assert math.isclose(expected, measured, rel_tol=1e-5, abs_tol=1e-8), (kind, name, measured, expected)
        page.click("#new")
        for t in ["V", "R", "C"]:
            page.click("#add-" + t)
        for a, b in [("0:a", "1:a"), ("1:b", "2:a"), ("2:b", "0:b")]:
            for pin in [a, b]:
                page.click(f'[data-pin="{pin}"]')
        page.click('[data-pin="0:b"]')
        page.click("#ground")
        page.select_option("#mode", "step")
        page.click("#run")
        data = page.evaluate("results")
        assert data, page.inner_text("#notice")
        assert abs(data["rows"][29][2] - 5 * (1 - math.exp(-1))) < .04
        page.fill("#field-val", "220n")
        page.locator("#field-val").press("Tab")
        assert page.evaluate("project.parts[2].val") == "220n"
        page.click("#undo")
        assert page.evaluate("project.parts[2].val") == "100n"
        page.click("#redo")
        page.reload()
        assert page.evaluate("project.parts[2].val") == "220n"
        page.click("#new")
        page.click("#add-R")
        page.click("#run")
        assert page.locator("#notice").get_attribute("class") == "bad"
        page.set_input_files("#file", Path("examples/rc-lowpass.cforge"))
        page.wait_for_function("project.parts.length === 3")
        page.select_option("#mode", "ac")
        page.click("#run")
        assert "VOUT" in page.evaluate("results.names")
        page.click("#optimize")
        assert "E12 cutoff" in page.inner_text("#notice")
        with page.expect_download() as downloaded:
            page.click("#spice")
        deck = Path(tmp) / "filter.cir"
        downloaded.value.save_as(deck)
        page.click("#new")
        page.set_input_files("#file", deck)
        page.wait_for_function("project.parts.length === 3")
        page.click("#run")
        assert "VOUT" in page.evaluate("results.names")
        page.click("#plus")
        page.click("#minus")
        page.click("#fit")
        with page.expect_download() as downloaded:
            page.click("#csv")
        data_csv = Path(tmp) / "ac.csv"
        downloaded.value.save_as(data_csv)
        assert len(data_csv.read_text().splitlines()) == 302
        assert not errors, errors
        browser.close()
        print("Browser editing, persistence, transient and native AC/DC checks passed.")


if __name__ == "__main__":
    main()
