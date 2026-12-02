# STC-46 intake (version 0.46)

Items for the requirements intake of the 0.46 package. The operator opens the package.

1. **Retire the `release_notes_path` label in the update file.** Operator ruling of 2026-12-02
   (`stc-44-test-and-package-hygiene/decisions.md §20`, `forward-scope-register.md` DEF-5). Since 0.44 the app does
   not need the label. The update files of 0.44 and 0.45 still carry it in the old form
   (`docs/release/<folder>/release-notes.md`) so that installed apps of 0.43 and older accept them. In 0.46: the
   release tool stops writing the label, the field leaves the schema, and the legacy string leaves the package-name
   guard's list. Precondition (operator): the test community is on 0.45.
