use quote::ToTokens;
use std::fmt::Display;

#[derive(Debug, Default)]
pub struct Problems {
    errors: Vec<String>,
}

impl Problems {
    /// Add a problem to the set we have found.
    ///
    /// #Parameters:
    /// 'thing' - The part of the function signature that does not match
    /// 'required' - The value that was required/expected.
    /// 'actual' - What was actually found (and does not meet the requirement/expectation)
    pub(crate) fn add(&mut self, thing: &str, required: impl Display, actual: impl Display) {
        self.errors.push(format!(
            "{}: Required {}, but found {}",
            thing,
            required.to_string(),
            actual.to_string()
        ));
    }

    /// Add a simple message to the set of problems.
    ///
    /// #Parameters:
    /// 'message' - The message to describe the problem
    pub(crate) fn add_simple(&mut self, message: &str) {
        self.errors.push(message.to_string());
    }

    /// True if there are problems, false otherwise.
    pub(crate) fn has_any(&self) -> bool {
        !self.errors.is_empty()
    }

    /// Convert the collected problems into a combined compiler error.
    pub(crate) fn into_error(self, tokens: &impl ToTokens) -> syn::Error {
        let mut syn_errors =
            syn::Error::new_spanned(tokens, "Signature does not meet the contract");
        self.errors
            .into_iter()
            .for_each(|message| syn_errors.combine(syn::Error::new_spanned(tokens, message)));
        syn_errors
    }
}
