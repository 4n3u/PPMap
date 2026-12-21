"""Shared manual game-region profile (auto / domestic / international).

The launcher writes state/game_profile.json when the user flips the UI switch.
Capture workers read it on every capture, so no service restart is required.
PP_GAME_PROFILE can still override it for diagnostics.
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
PROFILE_PATH = os.path.join(HERE, "state", "game_profile.json")
PROFILES = ("auto", "domestic", "international")


def get_profile():
    env = (os.environ.get("PP_GAME_PROFILE") or "").strip().lower()
    if env in ("international", "domestic"):
        return env
    try:
        with open(PROFILE_PATH, encoding="utf-8-sig") as f:
            data = json.load(f)
        value = str((data or {}).get("profile", "auto")).strip().lower()
        if value in PROFILES:
            return value
    except Exception:
        pass
    return "auto"
