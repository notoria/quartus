;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Logger
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

extern _log_insn
extern _log_state

;%define debug

%macro log_insn 0
    %ifdef debug
    mov rax, qword [rbx]
    prologue
    mov rsi, rax ; Insn
    mov rdi, rbp ; &mut Machine
    call _log_insn
    epilogue
    %endif
%endm

%macro log_state 0
    %ifdef debug
    prologue
    mov rdi, rbp ; &mut Machine
    call _log_state
    epilogue
    %endif
%endm

