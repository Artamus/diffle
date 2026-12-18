# Coding standards / style guide

## Code organization

- Public entry points go first.
- Private items should be grouped by responsibility.
- Within groups, higher level operations should come before helper functions.
- Supporting private types should be kept near the functions that use them.

## Testing

- Example-based tests specify expected behavior in concrete cases.
- Property-based tests (`proptest`) exercise invariants that should hold across a wide range of inputs.
- Properties should be derived from the public contract or an independent reference implementation.
