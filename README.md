# Context operations

Three Capability crates share this repository. Select each independently
in the Xmip workspace.

- [Promote](promote/) reads Message content into context.
- [Assign](assign/) sets context values.
- [Demote](demote/) writes values to Message content or artifact configuration.

The context model stays in Foundation. Work Process and Transform remain
independent consumers. Run the following from the Xmip workspace root.

~~~sh
cargo test --locked -p xmip-core-promote -p xmip-core-assign -p xmip-core-demote
~~~
