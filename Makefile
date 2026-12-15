.PHONY: help validate format

PYTHON ?= python3

help:
	@printf '%s\n' \
		'make validate  Validate the target registry and JSON schemas' \
		'make format    Check JSON formatting with Python stdlib'

validate:
	$(PYTHON) tools/validate_registry.py

format:
	$(PYTHON) -m json.tool manifests/targets.json >/dev/null
	$(PYTHON) -m json.tool manifests/targets.schema.json >/dev/null
	$(PYTHON) -m json.tool schemas/scenario.schema.json >/dev/null
