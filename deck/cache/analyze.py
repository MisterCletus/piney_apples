#!/usr/bin/env python3
"""Summarize a Cache60 redraw.csv locally. Only aggregate counts go to stdout."""
import argparse
import csv
from collections import Counter
from pathlib import Path


def field(row):
    return (int(row["start_us"]) >= 2_000_000 and row["speed"] == "1x"
            and row["context"] == "field")


def analyze(rows):
    counts = Counter()
    previous = None
    for row in rows:
        def number(name):
            return int(row[name] or 0)

        # Reserve accounting includes setup, menus, fast forward and warmup.
        counts["budget_bytes"] = max(counts["budget_bytes"], number("budget_bytes"))
        counts["peak_charge_bytes"] = max(counts["peak_charge_bytes"], number("reserve_charged"))
        for name in ("reserve_hits", "reserve_saved_bytes", "evicted"):
            counts[name] += number(name)
        if number("finish_interval_us") > 33_000:
            counts["gaps_over_33ms"] += 1
            counts["setup_over_33ms"] += row["context"] == "setup"
        if field(row):
            counts["redraws"] += 1
            counts["missed_slots"] += number("missed_slots")
            if row["decision"] in ("midpoint", "low_match"):
                counts["evaluated"] += 1
                large = number("camera_travel") > 350
                counts["over_350"] += large
                if row["decision"] == "low_match":
                    counts["low_match"] += 1
                    counts["low_over_350"] += large
                    counts["low_no_new_texture"] += row["file_new"] == row["upload_new"] == "0"
                    counts["low_with_npc_distance"] += row["nearest_npc_xz"] != ""
                    counts["low_all_node_draws_matched"] += (
                        number("node_candidates") > 0 and number("node_matched") == number("node_candidates")
                    )
            # Only adjacent rows count. Never join across an excluded interval.
            if previous and field(previous):
                if previous["decision"] == "low_match" and row["pose"] == "repeat":
                    counts["low_then_repeat"] += 1
                if (previous["decision"] == "midpoint" and row["decision"] == "exact"
                        and row["shadow_changed"] in ("0", "1")):
                    counts["shadow_pairs"] += 1
                    counts["shadow_held"] += row["shadow_changed"] == "0"
                    if any(int(previous[k] or 0) > 0 for k in
                           ("player_travel", "camera_travel", "camera_turn_mdeg")):
                        counts["moving_shadow_pairs"] += 1
                        counts["moving_shadow_held"] += row["shadow_changed"] == "0"
        previous = row
    return counts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("redraw_csv", type=Path, nargs="+")
    args = parser.parse_args()
    for index, path in enumerate(args.redraw_csv, 1):
        with path.open(encoding="utf-8-sig", newline="") as source:
            try:
                stats = analyze(csv.DictReader(source))
            except (KeyError, ValueError, TypeError) as exc:
                parser.error(f"Run {index} needs a valid Cache60 redraw.csv ({exc})")
        print(f"Run {index}")
        for name, value in sorted(stats.items()):
            print(f"  {name:<32} {value}")


if __name__ == "__main__":
    main()
