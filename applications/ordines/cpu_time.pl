cpu_time(G_0) :-
    S = s(_,_),
    '$b'(get, B0),
    '$cpu_time'(S, G_0, B0).

'$cpu_time'(S, G_0, B0) :-
    '$b'(get, B1),
    '$cpu_time'(H0),
    '$term_arg0'(put, 0, S, H0),
    call(G_0),
    '$cpu_time'(I),
    '$b'(get, B),
    S = s(I0,_),
    '$float_add'(Dt, I0, I),
    '$write_atomic'(user_error, '   % CPU Time: '),
    '$write_atomic'(user_error, Dt),
    '$write_atomic'(user_error, '\n'),
    '$stream_flush'(user_error),
    '$reset_cpu_time'(S, B1, B, B0).
'$cpu_time'(S, _G_0, _B0) :-
    '$cpu_time'(I),
    S = s(I0,_),
    '$float_add'(Dt, I0, I),
    '$write_atomic'(user_error, '   % CPU Time: '),
    '$write_atomic'(user_error, Dt),
    '$write_atomic'(user_error, '\n'),
    '$stream_flush'(user_error),
    false.

'$reset_cpu_time'(_, B, B, B0) :-
    '$b'(put, B0).
'$reset_cpu_time'(_, _, _, _).
'$reset_cpu_time'(S, _, _, _) :-
    '$cpu_time'(H0),
    '$term_arg0'(put, 0, S, H0),
    false.
