:- library("list").
:- library("format").
:- library("reif").


% RUST_LOG=prolog_machine::cgenerator=trace ordines -t halt 3>&1 1>&2 2>&3 \
%     | grep -E '\] "' \
%     | sed -e 's/\[.*\] //g' -e 's/"/'\''/g' -e 's/$/&./g'

all(Si) :-
    stream_read(Si, [], PI), !,
    '$pdb_delink',
    '$pdb_disassemble'(PI, Is0),
    '$pdb_assemble'(PI, Is0),
    '$pdb_disassemble'(PI, Is1),
    if_(Is0=Is1, true, portray_clause(user_error, Is0-Is1)),
    all(Si).
all(_).

test :-
    stream_from_file("/tmp/pindicators.pl", [read], [], Si),
    all(Si),
    stream_close(Si, []).
