---
type: how-to
description: "Write a typed functional requirement and validate its acceptance criteria and links."
---

# How to write a requirement

Use a functional requirement to state one system obligation and the acceptance criteria that show when it is met.

## Steps

1. Run `quoin module ensure-defaults`. Set `ISO_MODULE` to the installed ISO module directory from `quoin module list`, then copy the ISO module's `FR` template into the repository's functional requirements directory:

```bash
mkdir -p spec/functional
cp "$ISO_MODULE/templates/fr.md" spec/functional/FR-001.md
```

`ISO_MODULE` is the installed module directory that contains `manifest.yaml`. If the installed release predates the rename, copy `"$ISO_MODULE/skeletons/fr.md"` instead. Replace the example ID and title, then write the Description as a single observable obligation.

2. Use an Acceptance Criteria table with these columns:

```markdown
| ID | Criteria | Verification |
|---|---|---|
| FR-001-AC-1 | The import result contains the artifact after a matching digest. | Test |
| FR-001-AC-2 | The import result rejects an artifact with a mismatched digest. | Test |
```

Give each criterion a stable ID. Use `Inspection`, `Analysis`, `Demonstration`, `Test`, or a method ID supplied by the Process module in the Verification column.

Keep the `Dependencies` section from the template. List upstream documents there, or write `None` when there are no upstream documents. The released module requires this section.

3. Add an explicit relationship in frontmatter when the requirement satisfies a user story or relates to another artifact:

```yaml
relationships:
  - target: "ix://agent-ix/example/US-001"
    type: satisfies
```

Frontmatter relationship targets use `ix://org/repo/name`. In body prose (Description, Dependencies), link same-repository artifacts with a relative path such as `[US-001](../usecase/US-001-artifact-import.md)`.

4. From the repository root, validate the requirement with the installed modules:

```bash
quire validate spec/functional/FR-001.md
```

Quire checks the requirement structure and warns on relationship types outside the allowed vocabulary. Fix the diagnostics that name your document before relying on the criterion IDs in tests or reviews. A line that names only an installed module, such as `semantic.unused-import`, is about that module and needs no change to your requirement.

## Result

The requirement passes structural validation and its relationship type is in the allowed vocabulary. The acceptance-criteria IDs are ready for test and review references.
