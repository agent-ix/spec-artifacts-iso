"""Live filament-core checks for ISO module activation."""

from __future__ import annotations

import json
import os
import pathlib
import re
import urllib.error
import urllib.request

import pytest
import yaml

REPO_ROOT = pathlib.Path(__file__).resolve().parents[1]
MANIFEST_PATH = REPO_ROOT / "spec_artifacts_iso" / "manifest.yaml"
pytestmark = pytest.mark.integration


def _live_service_config() -> tuple[str, str]:
    """Require an explicitly configured live service and operator token."""
    base_url = os.environ.get("FILAMENT_CORE_BASE_URL", "").rstrip("/")
    token = os.environ.get("FILAMENT_CORE_PLATFORM_OPERATOR_TOKEN", "")
    if not base_url or not token:
        pytest.fail(
            "live activation tests require FILAMENT_CORE_BASE_URL and "
            "FILAMENT_CORE_PLATFORM_OPERATOR_TOKEN; provision a clean "
            "filament-core-service deployment and platform-operator token"
        )
    return base_url, token


def _request_json(
    base_url: str,
    token: str,
    path: str,
    *,
    method: str = "GET",
    body: dict | None = None,
) -> tuple[int, dict | list | None]:
    """Call the real service API and return its HTTP status and JSON body."""
    data = None if body is None else json.dumps(body).encode("utf-8")
    headers = {"Authorization": f"Bearer {token}"}
    if data is not None:
        headers["Content-Type"] = "application/json"
    request = urllib.request.Request(
        f"{base_url}/api/v1{path}", data=data, headers=headers, method=method
    )
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            raw = response.read()
            return response.status, json.loads(raw) if raw else None
    except urllib.error.HTTPError as error:
        raw = error.read()
        return error.code, json.loads(raw) if raw else None


@pytest.fixture(scope="module")
def activation_roundtrip() -> dict[str, dict | int | None]:
    """Activate the unchanged ISO manifest once, then repeat it on a clean service."""
    base_url, token = _live_service_config()
    manifest = yaml.safe_load(MANIFEST_PATH.read_text(encoding="utf-8"))
    module_name = manifest["name"]

    existing_status, existing = _request_json(
        base_url, token, f"/modules/{module_name}"
    )
    assert existing_status == 404, (
        "IT-001 requires a clean service with no prior activation; "
        f"GET /modules/{module_name} returned {existing_status}: {existing}"
    )

    first_status, first = _request_json(
        base_url, token, "/modules/activate", method="POST", body=manifest
    )
    assert first_status == 200, f"first activation returned {first_status}: {first}"
    assert isinstance(first, dict)

    second_status, second = _request_json(
        base_url, token, "/modules/activate", method="POST", body=manifest
    )
    assert second_status == 200, f"repeat activation returned {second_status}: {second}"
    assert isinstance(second, dict)
    return {
        "first_status": first_status,
        "first": first,
        "second_status": second_status,
        "second": second,
    }


class TestModuleActivation:
    """Verify activation and content-hash idempotence against filament-core."""

    @pytest.mark.trace("FR-001-AC-2")
    def test_fr001_ac2_clean_service_accepts_manifest(
        self, activation_roundtrip: dict[str, dict | int | None]
    ) -> None:
        """
        Description:
            Activate the ISO manifest against a clean filament-core service.
        Assumptions:
            A fresh service and platform-operator bearer token are configured.
        Criteria:
            The real activation endpoint returns HTTP 200 and a persisted module ID.
        Trace: FR-001-AC-2
        """
        first = activation_roundtrip["first"]
        assert activation_roundtrip["first_status"] == 200
        assert isinstance(first, dict)
        assert first["module"]["name"] == "spec-artifacts-iso"
        assert first["module"]["id"]
        assert first["skipped"] is False

    @pytest.mark.trace("FR-001-AC-3")
    def test_fr001_ac3_repeat_activation_is_noop_with_same_content_hash(
        self, activation_roundtrip: dict[str, dict | int | None]
    ) -> None:
        """
        Description:
            Re-submit the same ISO manifest to the real activation endpoint.
        Assumptions:
            The first activation in this module-scoped live fixture succeeded.
        Criteria:
            The repeat is skipped and preserves the module ID and SHA-256 content hash.
        Trace: FR-001-AC-3
        """
        first = activation_roundtrip["first"]
        second = activation_roundtrip["second"]
        assert activation_roundtrip["second_status"] == 200
        assert isinstance(first, dict) and isinstance(second, dict)
        first_module = first["module"]
        second_module = second["module"]
        first_hash = first_module["manifest"].get("_content_hash")
        second_hash = second_module["manifest"].get("_content_hash")
        assert second["skipped"] is True
        assert second_module["id"] == first_module["id"]
        assert isinstance(first_hash, str) and re.fullmatch(r"[0-9a-f]{64}", first_hash)
        assert isinstance(second_hash, str) and re.fullmatch(
            r"[0-9a-f]{64}", second_hash
        )
        assert second_hash == first_hash
