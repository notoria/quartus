;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
;   Control instructions
;; - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -

extern _mm
extern _gc
;extern _br
extern _pa
extern _rt
extern _fn
; extern _cp

;   NoP
_allocate:
    mov rcx, rdx
    stck_index .e, .b, .o, rax
    ; mov rdx, 0x0|(('E'|(0x1<<24))<<ar_bits)
    ; mk_cc atm, rdx
    mov rdx, c.con|((cc.atm|((0x0|(('E'|(0x1<<24))<<ar_bits))<<cc_tbits))<<(c_fbits+c_tbits))
    mov qword [r11 + 0x8 * rax], rdx ; Tag
    add rax, 0x1
    mov rdx, r14
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x0)], rdx ; E
    mov r14, rax
    mov rdx, r12
    sub rdx, qword [rbp + code]
    shr rdx, 0x3
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x1)], rdx ; L
    mov rdx, rcx
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (rax + 0x2)], rdx ; NoP
    add rax, 0x2
    jmp .test
.loop:
    add rax, 0x1
    mov rdx, rax
    mk_ca stack, rdx
    mov qword [r11 + 0x8 * rax], rdx
    sub rcx, 0x1
.test:
    cmp rcx, 0x0
    jnz .loop
    next
.size: dq $ - _allocate

;
_deallocate:
    mov r12, qword [r11 + 0x8 * (r14 + 0x1)] ; L
    shr r12, c_tbits+c_fbits+cc_tbits+cci_tbits
    shl r12, 0x3
    add r12, qword [rbp + code]
    mov r14, qword [r11 + 0x8 * (r14 + 0x0)] ; E
    shr r14, c_tbits+c_fbits+cc_tbits+cci_tbits
    next
.size: dq $ - _deallocate

;   PA, NoP
_call:
    mov rax, (1<<p.addr_bits)-1
    and rax, rdx
    cmp r14, r15
    jb .skip
    shr rdx, p.addr_bits
    mk_cci tiny, rdx
    mov qword [r11 + 0x8 * (r14 + 0x2)], rdx
.skip:
    mov r12, rbx    ; L <- P
;    prologue
;    mov rsi, rax    ; PA
;    mov rdi, rbp    ; &mut Machine
;    call _br
;    epilogue
;    cmp byte [rbp + fail], true
;    je _backtrack
;    next
;.size: dq $ - _call
    sub rbx, 0x8
    prologue
    mov rsi, rax    ; PA
    mov rdi, rbp    ; &mut Machine
    call _pa
    epilogue
.loop:
    mov r8, rax
    and r8, pa_tmask
    shr rax, pa_tbits
    cmp r8, pa.runtime
    je .runtime
    mov rdx, rax
    and rdx, ar_mask
    shr rax, ar_bits
    mov byte [rbp + NoA], dl
    ; push rax
    ; push r8
    ; prologue
    ; xor rsi, rsi    ; bool
    ; mov rdi, rbp    ; &mut Machine
    ; call _gc
    ; epilogue
    ; pop r8
    ; pop rax
    cmp r8, pa.function
    je .function
    cmp r8, pa.compiled
    je .compiled
    ud2
.compiled:
    shl rax, 0x3
    add rax, qword [rbp + code]
    mov rbx, rax
    next
.function:
    prologue
    mov rsi, rax    ; Function
    mov rdi, rbp    ; &mut Machine
    call _fn
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    next
.runtime:
    prologue
    mov rsi, rax    ; PI
    mov rdi, rbp    ; &mut Machine
    call _rt
    epilogue
    jmp .loop
.size: dq $ - _call

;   PA
_execute:
    ;; mov rax, (1<<p.addr_bits)-1
    ;; and rdx, rax
;    prologue
;    mov rsi, rdx    ; PA
;    mov rdi, rbp    ; &mut Machine
;    call _br
;    epilogue
;    cmp byte [rbp + fail], true
;    je _backtrack
;    next
;.size: dq $ - _execute
    mov rax, rdx
    sub rbx, 0x8
    prologue
    mov rsi, rax    ; PA
    mov rdi, rbp    ; &mut Machine
    call _pa
    epilogue
.loop:
    mov r8, rax
    and r8, pa_tmask
    shr rax, pa_tbits
    cmp r8, pa.runtime
    je .runtime
    mov rdx, rax
    and rdx, ar_mask
    shr rax, ar_bits
    mov byte [rbp + NoA], dl
    ; push rax
    ; push r8
    ; prologue
    ; xor rsi, rsi    ; bool
    ; mov rdi, rbp    ; &mut Machine
    ; call _gc
    ; epilogue
    ; pop r8
    ; pop rax
    cmp r8, pa.function
    je .function
    cmp r8, pa.compiled
    je .compiled
    ud2
.compiled:
    shl rax, 0x3
    add rax, qword [rbp + code]
    mov rbx, rax
    next
.function:
    prologue
    mov rsi, rax    ; Function
    mov rdi, rbp    ; &mut Machine
    call _fn
    epilogue
    cmp byte [rbp + fail], true
    je _backtrack
    next
.runtime:
    prologue
    mov rsi, rax    ; PI
    mov rdi, rbp    ; &mut Machine
    call _rt
    epilogue
    jmp .loop
.size: dq $ - _execute

;
_return:
    sub rbx, 0x8
    jmp _backtrack
.size: dq $ - _return

;
_proceed:
    mov rbx, r12    ; P <- L
    next
.size: dq $ - _proceed
