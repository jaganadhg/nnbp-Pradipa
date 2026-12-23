use lrlex::CTLexerBuilder;
use lrpar::RecoveryKind;

fn main() {
    CTLexerBuilder::new()
        .lrpar_config(|parser| {
            // lrpar's error recovery is limited by time, so its result could differ
            // between the command line and the browser.
            parser
                .recoverer(RecoveryKind::None)
                .grammar_in_src_dir("pradipa.y")
                .unwrap()
        })
        // The layout step in parse.rs adds INDENT and DEDENT.
        .allow_missing_terms_in_lexer(true)
        .lexer_in_src_dir("pradipa.l")
        .unwrap()
        .build()
        .unwrap();
}
