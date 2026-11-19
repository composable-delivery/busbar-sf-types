export type Metadata = { fullName?: string };
export type ApexComp = Metadata & { mode: ZzMode; symbols: ZzSymbols; emptyFirst: ZzEmptyFirst };
export type ZzMode =
    | 'delete-only'
    | 'LA_Chat'
    | 'ios'
    | 'IOS'
    | 'Value (Legacy)'
    | '9lives'
    | 'Self'
    | 'a-b'
    | 'a_b'
    | 'a b'
    | 'ios';
export type ZzSymbols = '' | '-' | '+/' | 'Empty';
export type ZzEmptyFirst = 'Empty' | '';
