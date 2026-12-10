# Sigver

An attribute macro that can perform loose signature verification of functions (typically for code generation 
verification).

## TLDR

Use a rust attribute to flag compile time errors if the function signature does not match a design-time constraint.

e.g. Allowing a type to be Arc<T> without requiring it in design.
```rust
#[sigver::assert(pub(crate) fn new() -> TestClass{})]
pub(crate) fn new() -> Arc<TestClass> {
}
```

## Overview

### Purpose

This crate is primarily intended to allow code-generation from a design/model to verify the implementation of a
function meets a simple design contract, while allowing implementation concerns to be changed. 

This allows a pre-implementation design process to concentrate on the higher level design without worrying about all the
rust specific implementation details (references, ownership, generics, Box<>/Rc<>/Arc<> etc.). This should reduce the 
need to over-design in a generated model (e.g. A model from a UML or visual modeling tool), and allow the implementation
concerns to stay in the code rather than the model, which should reduce round-tripping.

### Where it fits?

The macro is intended to be used from a code-generation process and attached to the actual user modifiable function.
Something like this:

```rust
// >> Generated Code Section
...
#[sigver::assert(pub(crate) fn new() -> TestClass{})]
// >> End of Gen Code Section
// >> Start of modifiable code section
pub(crate) fn new() -> TestClass {
}
// >> End of modifiable code section
```

where the #[sigver::assert(...)] macro is generated on each round trip and user modifications to the actual signature
and body are preserved on a round trip (or the actual code is held in the visual modeling tool as implementation).

### Compilation Failure

When the real function does not meet the assertion, a compilation error will occur.

For instance:
```rust
#[sigver::assert(pub fn get_a(self) -> TestParamA{})]
pub fn get_a(&self, foo: u32) -> TestParamB {
    TestParamA()
}
```

will result in compiler errors including:
```
error: Signature does not meet the contract
51 |     pub fn get_a(&self, foo: u32) -> TestParamB {

error: Non-Self Parameter List Length: Required 0, but found 1
51 |     pub fn get_a(&self, foo: u32) -> TestParamB {

error: Return Parameter Type: Required TestParamA, but found TestParamB
51 |     pub fn get_a(&self, foo: u32) -> TestParamB {

```

## What is verified?

The verifications are:

* function name is identical
* function visibility is correct
* number of parameters
* presence of a self parameter
* parameter names are identical
* function is async or not
* parameter type is 'consistent'

What variation is allowed:

* Reference (&) is not asserted
* Whether the function is generic is not asserted
* Hence, function lifetimes are not asserted
* Lifetimes of parameters are not asserted
* Parameters may be wrapped with generics provided the inner type matches

## Version History

| Version | Notes            |
|---------|------------------|
| 1.0.0   | Initial Release. |