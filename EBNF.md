program         ::= { statement } ;

statement       ::= variable_decl
                 | inferred_decl
                 | function_decl
                 | expression_stmt ;

variable_decl   ::= ("let" | "mlet") IDENT ":" type "=" expression ";" ;

inferred_decl   ::= IDENT ":=" expression ";" ;

function_decl   ::= full_function | inline_function ;

full_function   ::= "Fn" IDENT "(" parameters? ")" ":" type "{" "ret" expression ";" "}" ;

inline_function ::= "fn" IDENT "(" parameters? ")" ":" type "=>" expression ";" ;

parameters      ::= parameter { "," parameter } ;
parameter       ::= IDENT ":" type ;

type            ::= primitive_type
                 | "array" "<" type ">" ;

primitive_type  ::= "i8" | "i16" | "i32" | "i64"
                  | "u8" | "u16" | "u32" | "u64"
                  | "single" | "double"
                  | "bool"
                  | "char" | "char[]" ;

expression_stmt ::= expression ";" ;

expression      ::= pipe_expr ;

pipe_expr       ::= value { pipe_op value } ;

pipe_op         ::= "->" | "->|" | "->||" ;

value           ::= literal
                 | IDENT
                 | function_call ;

function_call   ::= IDENT "(" arguments? ")" ;
arguments       ::= expression { "," expression } ;

literal         ::= NUMBER | STRING | CHAR | BOOL ;

IDENT           ::= ? identifier token ? ;
NUMBER          ::= ? numeric literal ? ;
STRING          ::= ? string literal ? ;
CHAR            ::= ? character literal ? ;
BOOL            ::= "true" | "false" ;
