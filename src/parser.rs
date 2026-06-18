//! Used to parse and execute parser, use [`logo_parser`] to complete

use crate::{
    exec, expr,
    token::{self, Token},
};
use chumsky::{
    input::{Input, Stream},
    Parser,
};
use logos::Logos;
use unsvg::Image;
/// Parses the given Logo script and produces a rendered image.
///
/// # Arguments
///
/// * `script` - A string slice containing the Logo script to be parsed.
/// * `canvas_size` - A tuple specifying the width and height of the canvas in pixels.
///
/// # Returns
///
/// A `Result` that, on success, contains the rendered image. On failure, it contains an error message.
///
/// # Errors
///
/// Returns an error if the script cannot be parsed or if there's an error during execution.
pub fn parse_logo_script(script: &str, canvas_size: (u32, u32)) -> Result<Image, String> {
    // Reset the global parser state before processing new input
    token::TokenState::get_instance().reset();

    // Initialize the script executor with the specified canvas size
    let mut executor = exec::ScriptExecutor::new(canvas_size.0, canvas_size.1);

    // Transform the input script into a sequence of tokens, replacing lexing errors with a generic error token
    let token_sequence = Token::lexer(script)
        .spanned()
        .map(|(token_result, span)| {
            let token = token_result.unwrap_or(Token::Error);
            (token, span.into())
        })
        .collect::<Vec<_>>();

    // Construct a token stream suitable for the parser
    let end_pos = script.len();
    let token_stream = Stream::from_iter(token_sequence).spanned((end_pos..end_pos).into());

    // Attempt to parse the token stream into an abstract syntax tree (AST)
    let ast = expr::build_ast()
        .parse(token_stream)
        .into_result()
        .map_err(|parse_errors| format!("Parsing error: {:?}", parse_errors))?;

    // Execute the AST and handle any runtime errors
    executor
        .execute_ast(&ast)
        .map_err(|execution_error| format!("Execution error: {}", execution_error))?;

    // Retrieve and return the rendered image
    Ok(executor.finalize_image())
}
