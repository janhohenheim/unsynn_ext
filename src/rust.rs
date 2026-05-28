use std::str::FromStr;

use unsynn::*;

unsynn! {
    pub operator SingleEqual = "=";
    pub operator PoundBang = "#!";
    pub operator Apostrophe = "'";
    pub operator Underscore = "_";
    pub operator BracketOpen = "[";

    pub keyword KPub = "pub";
    pub keyword KIn = "in";
    pub keyword KConst = "const";
    pub keyword KRaw = "raw";
    pub keyword KEnum = "enum";
    pub keyword KRef = "ref";
    pub keyword KMut = "mut";
    pub keyword KReturn = "return";
    pub keyword KTry = "try";
    pub keyword KSelf = "self";
    pub keyword KDyn = "dyn";
    pub keyword KAsync = "async";
    pub keyword KAwait = "await";
    pub keyword KMove = "move";
    pub keyword KUnsafe = "unsafe";
    pub keyword KYield = "yield";
    pub keyword KWhile = "while";
    pub keyword KAuto = "auto";
    pub keyword KMod = "mod";
    pub keyword KDefault = "default";
    pub keyword KTrait = "trait";
    pub keyword KUnion = "union";
    pub keyword KType = "type";
    pub keyword KStatic = "static";
    pub keyword KStruct = "struct";
    pub keyword KExtern = "extern";
    pub keyword KFn = "fn";
    pub keyword KFor = "for";
    pub keyword KUse = "use";
    pub keyword KImpl = "impl";
    pub keyword KAs = "!";
    pub keyword KCrate = "crate";
    pub keyword KLet = "let";
    pub keyword KLoop = "loop";
    pub keyword KMatch = "match";
    pub keyword KIf = "if";
    pub keyword KElse = "else";
    pub keyword KBreak = "break";
    pub keyword KContinue = "continue";
    pub keyword KBom = "\u{feff}";


    pub struct Attribute {
        style: AttrStyle,
        meta: BracketGroupContaining<Meta>,
    }

    pub enum AttrStyle {
        Outer(Pound),
        Inner(PoundBang),
    }

    pub enum Visibility {
        Restricted(VisRestricted),
        Public(KPub),
        Inherited(),
    }

    pub struct VisRestricted {
        pub pub_token: KPub,
        pub vis: ParenthesisGroupContaining<(Option<KIn>, Path)>
    }

    pub enum Meta {
        Path(Path),
        List(MetaList),
        NameValue(MetaNameValue),
    }

    pub struct MetaNameValue {
        pub path: Path,
        pub eq_token: SingleEqual,
        pub value: Expr,
    }

    pub struct MetaList {
        pub path: Path,
        pub content: MacroContent,
    }

    pub enum MacroContent {
        Paren(ParenthesisGroup),
        Brace(BraceGroup),
        Bracket(BracketGroup),
    }


    pub struct Path {
        pub leading: Option<PathSep>,
        pub path: PathSepDelimitedVec<Ident>,
    }

    pub struct Abi {
        pub extern_token: KExtern,
        pub name: Option<CachedLiteral>,
    }

    pub struct Generics {
        pub lt_token: Option<Lt>,
        pub params: CommaDelimitedVec<GenericParam>,
        pub gt_token: Option<Gt>,
    }

    pub enum GenericParam {
        Lifetime(LifetimeParam),
        Type(TypeParam),
        Const(ConstParam),
    }

    pub struct ConstParam {
        pub attrs: Vec<Attribute>,
        pub const_token: KConst,
        pub ident: Ident,
        pub colon_token: Colon,
        pub ty: Type,
        pub eq_token: Option<SingleEqual>,
        pub default: Option<Expr>,
    }

    pub struct TypeParam {
        pub attrs: Vec<Attribute>,
        pub ident: Ident,
        pub colon_token: Option<Colon>,
        pub bounds: DelimitedVec<TypeParamBound, Plus, TrailingDelimiter::Forbidden>,
        pub eq_token: Option<SingleEqual>,
        pub default: Option<Type>,
    }

    pub enum TypeParamBound {
        Trait(TraitBound),
        Lifetime(Lifetime),
        PreciseCapture(PreciseCapture),
        Verbatim(TokenStream),
    }

    pub struct PreciseCapture {
        pub use_token: KUse,
        pub lt_token: Lt,
        pub lifetimes: CommaDelimitedVec<CapturedParam>,
        pub gt_token: Gt,
    }

    pub enum CapturedParam {
        Lifetime(Lifetime),
        Ident(Ident),
    }

    pub enum TraitBound {
        Paren(ParenthesisGroupContaining<TraitBoundContent>),
        Bare(TraitBoundContent),
    }

    pub struct TraitBoundContent {
        pub modifier: TraitBoundModifier,
        pub lifetimes: Option<BoundLifetimes>,
        pub path: Path,
    }

    pub struct BoundLifetimes {
        pub for_token: KFor,
        pub lt_token: Lt,
        pub lifetimes: CommaDelimitedVec<GenericParam>,
        pub gt_token: Gt,
    }

    pub enum TraitBoundModifier {
        Maybe(Question),
        None(),
    }

    pub struct LifetimeParam {
        pub attrs: Vec<Attribute>,
        pub lifetime: Lifetime,
        pub colon_token: Option<Colon>,
        pub bounds: DelimitedVec<Lifetime, Plus, TrailingDelimiter::Forbidden>
    }

    pub struct Lifetime {
        pub apostrophe: Apostrophe,
        pub ident: Ident,
    }

    pub struct Signature {
        pub constness: Option<KConst>,
        pub asyncness: Option<KAsync>,
        pub unsafety: Option<KUnsafe>,
        pub abi: Option<Abi>,
        pub fn_token: KFn,
        pub ident: CachedIdent,
        pub generics: Generics,
        pub inputs: ParenthesisGroupContaining<(CommaDelimitedVec<FnArg>, Option<Variadic>)>,
        pub output: ReturnType,
    }

    pub enum FnArg {
        Receiver(Receiver),
        Typed(PatType),
    }

    pub struct Receiver {
        pub attrs: Vec<Attribute>,
        pub reference: Option<(And, Option<Lifetime>)>,
        pub mutability: Option<KMut>,
        pub self_token: KSelf,
        pub colon_token: Option<Colon>,
        pub ty: Box<Type>,
    }

    pub struct PatType {
        pub attrs: Vec<Attribute>,
        pub pat: Box<Pat>,
        pub colon_token: Colon,
        pub ty: Box<Type>,
    }

    pub struct Variadic {
        pub attrs: Vec<Attribute>,
        pub pat: Option<(Box<Pat>, Colon)>,
        pub dots: Ellipsis,
        pub comma: Option<Comma>,
    }

    pub enum Type {
        Array(TypeArray),
        BareFn(TypeBareFn),
        Group(TypeGroup),
        ImplTrait(TypeImplTrait),
        Infer(TypeInfer),
        Macro(TypeMacro),
        Never(TypeNever),
        Paren(TypeParen),
        Path(TypePath),
        Ptr(TypePtr),
        Reference(TypeReference),
        Slice(TypeSlice),
        TraitObject(TypeTraitObject),
        Tuple(TypeTuple),
        Verbatim(TokenStream),
    }

    pub struct TypeTuple {
        pub elems: ParenthesisGroupContaining<CommaDelimitedVec<Type>>,
    }

    pub struct TypeTraitObject {
        pub dyn_token: Option<KDyn>,
        pub bounds: DelimitedVec<TypeParamBound, Plus, TrailingDelimiter::Forbidden>,
    }

    pub struct TypeSlice {
        pub elem: BracketGroupContaining<Box<Type>>,
    }

    pub struct TypeReference {
        pub and_token: And,
        pub lifetime: Option<Lifetime>,
        pub mutability: Option<KMut>,
        pub elem: Box<Type>,
    }

    pub struct TypePtr {
        pub star_token: Star,
        pub const_token: Option<KConst>,
        pub mutability: Option<KMut>,
        pub elem: Box<Type>,
    }

    pub struct TypePath {
        pub qself: Option<QSelf>,
        pub path: Path,
    }

    pub struct QSelf {
        pub lt_token: Lt,
        pub ty: Box<Type>,
        // todo: pub position: usize,
        pub as_token: Option<KAs>,
        pub gt_token: Gt,
    }

    pub struct TypeParen {
        pub elem: ParenthesisGroupContaining<Box<Type>>,
    }

    pub struct TypeNever {
        pub bang_token: Bang,
    }

    pub struct TypeMacro {
        pub mac: Macro,
    }

    pub struct Macro {
        pub path: Path,
        pub bang_token: Bang,
        pub content: MacroContent,
    }

    pub struct TypeInfer {
        pub underscore_token: Underscore,
    }

    pub struct TypeImplTrait {
        pub impl_token: KImpl,
        pub bounds: DelimitedVec<TypeParamBound, Plus, TrailingDelimiter::Forbidden>,
    }

    pub struct TypeGroup {
        pub group_token: Group,
        pub elem: Box<Type>,
    }

    pub struct TypeBareFn {
        pub lifetimes: Option<BoundLifetimes>,
        pub unsafety: Option<KUnsafe>,
        pub abi: Option<Abi>,
        pub fn_token: KFn,
        pub inputs: ParenthesisGroupContaining<CommaDelimitedVec<BareFnArg>>,
        pub variadic: Option<BareVariadic>,
        pub output: ReturnType,
    }

    pub struct BareVariadic {
        pub attrs: Vec<Attribute>,
        pub name: Option<(Ident, Colon)>,
        pub dots: Ellipsis,
        pub comma: Option<Comma>,
    }

    pub enum ReturnType {
        Type(RArrow, Box<Type>),
        Default(),
    }

    pub struct BareFnArg {
        pub attrs: Vec<Attribute>,
        pub name: Option<(Ident, Colon)>,
        pub ty: Type,
    }

    pub struct TypeArray {
        pub content: BracketGroupContaining<(Box<Type>, Semicolon, Expr)>,
    }

    pub enum Expr {
        Array(ExprArray),
        Assign(ExprAssign),
        Async(ExprAsync),
        Await(ExprAwait),
        Binary(ExprBinary),
        Block(ExprBlock),
        Break(ExprBreak),
        Call(ExprCall),
        Cast(ExprCast),
        Closure(ExprClosure),
        Const(ExprConst),
        Continue(ExprContinue),
        Field(ExprField),
        ForLoop(ExprForLoop),
        Group(ExprGroup),
        If(ExprIf),
        Index(ExprIndex),
        Infer(ExprInfer),
        Let(ExprLet),
        Lit(ExprLit),
        Loop(ExprLoop),
        Macro(ExprMacro),
        Match(ExprMatch),
        MethodCall(ExprMethodCall),
        Paren(ExprParen),
        Path(ExprPath),
        Range(ExprRange),
        RawAddr(ExprRawAddr),
        Reference(ExprReference),
        Repeat(ExprRepeat),
        Return(ExprReturn),
        Struct(ExprStruct),
        Try(ExprTry),
        TryBlock(ExprTryBlock),
        Tuple(ExprTuple),
        Unary(ExprUnary),
        Unsafe(ExprUnsafe),
        While(ExprWhile),
        Yield(ExprYield),
        Verbatim(TokenStream),
    }

    pub struct ExprYield {
        pub attrs: Vec<Attribute>,
        pub yield_token: KYield,
        pub expr: Option<Box<Expr>>,
    }

    pub struct ExprWhile {
        pub attrs: Vec<Attribute>,
        pub label: Option<Label>,
        pub while_token: KWhile,
        pub cond: Box<Expr>,
        pub body: Block,
    }

    pub struct ExprUnsafe {
        pub attrs: Vec<Attribute>,
        pub unsafe_token: KUnsafe,
        pub block: Block,
    }

    pub struct ExprUnary {
        pub attrs: Vec<Attribute>,
        pub op: UnOp,
        pub expr: Box<Expr>,
    }

    pub enum UnOp {
        Deref(Star),
        Not(Bang),
        Neg(Minus),
    }

    pub struct ExprTuple {
        pub attrs: Vec<Attribute>,
        pub elems: ParenthesisGroupContaining<CommaDelimitedVec<Expr>>,
    }

    pub struct ExprTryBlock {
        pub attrs: Vec<Attribute>,
        pub try_token: KTry,
        pub block: Block,
    }

    pub struct ExprTry {
        pub attrs: Vec<Attribute>,
        pub expr: Box<Expr>,
        pub question_token: Question,
    }

    pub struct ExprStruct {
        pub attrs: Vec<Attribute>,
        pub qself: Option<QSelf>,
        pub path: Path,
        pub content: BraceGroupContaining<ExprStructContent>,
    }

    pub struct FieldValue {
        pub attrs: Vec<Attribute>,
        pub member: Member,
        pub colon_token: Option<Colon>,
        pub expr: Expr,
    }

    pub struct ExprStructContent {
        pub fields: CommaDelimitedVec<FieldValue>,
        pub dot2_token: Option<DotDot>,
        pub rest: Option<Box<Expr>>,
    }

    pub struct ExprReturn {
        pub attrs: Vec<Attribute>,
        pub return_token: KReturn,
        pub expr: Option<Box<Expr>>,
    }

    pub struct ExprRepeat {
        pub attrs: Vec<Attribute>,
        pub content: BracketGroupContaining<ExprRepeatContent>,
    }

    pub struct ExprRepeatContent {
        pub expr: Box<Expr>,
        pub semi_token: Semicolon,
        pub len: Box<Expr>,
    }

    pub struct ExprReference {
        pub attrs: Vec<Attribute>,
        pub and_token: And,
        pub mutability: Option<KMut>,
        pub expr: Box<Expr>,
    }

    pub struct ExprParen {
        pub attrs: Vec<Attribute>,
        pub expr: ParenthesisGroupContaining<Box<Expr>>,
    }

    pub struct ExprPath {
        pub attrs: Vec<Attribute>,
        pub qself: Option<QSelf>,
        pub path: Path,
    }

    pub struct ExprRange {
        pub attrs: Vec<Attribute>,
        pub start: Option<Box<Expr>>,
        pub limits: RangeLimits,
        pub end: Option<Box<Expr>>,
    }

    pub struct ExprRawAddr {
        pub attrs: Vec<Attribute>,
        pub and_token: And,
        pub raw: KRaw,
        pub mutability: PointerMutability,
        pub expr: Box<Expr>,
    }

    pub enum PointerMutability {
        Const(KConst),
        Mut(KMut),
    }

    pub enum RangeLimits {
        HalfOpen(DotDot),
        Closed(DotDotEq),
    }

    pub struct ExprMethodCall {
        pub attrs: Vec<Attribute>,
        pub receiver: Box<Expr>,
        pub dot_token: Dot,
        pub method: Ident,
        pub turbofish: Option<AngleBracketedGenericArguments>,
        pub args: ParenthesisGroupContaining<CommaDelimitedVec<Expr>>,
    }

    pub struct AngleBracketedGenericArguments {
        pub colon2_token: Option<PathSep>,
        pub lt_token: Lt,
        pub args: CommaDelimitedVec<GenericArgument>,
        pub gt_token: Gt,
    }

    pub enum GenericArgument {
        Lifetime(Lifetime),
        Type(Type),
        Const(Expr),
        AssocType(AssocType),
        AssocConst(AssocConst),
        Constraint(Constraint),
    }

    pub struct AssocType {
        pub ident: Ident,
        pub generics: Option<AngleBracketedGenericArguments>,
        pub eq_token: SingleEqual,
        pub ty: Type,
    }

    pub struct AssocConst {
        pub ident: Ident,
        pub generics: Option<AngleBracketedGenericArguments>,
        pub eq_token: SingleEqual,
        pub value: Expr,
    }

    pub struct Constraint {
        pub ident: Ident,
        pub generics: Option<AngleBracketedGenericArguments>,
        pub colon_token: Colon,
        pub bounds: DelimitedVec<TypeParamBound, Plus, TrailingDelimiter::Forbidden>,
    }

    pub struct ExprMatch {
        pub attrs: Vec<Attribute>,
        pub match_token: KMatch,
        pub expr: Box<Expr>,
        pub arms: BraceGroupContaining<Vec<Arm>>,
    }

    pub struct Arm {
        pub attrs: Vec<Attribute>,
        pub pat: Pat,
        pub guard: Option<(KIf, Box<Expr>)>,
        pub fat_arrow_token: FatArrow,
        pub body: Box<Expr>,
        pub comma: Option<Comma>,
    }

    pub struct ExprMacro {
        pub attrs: Vec<Attribute>,
        pub mac: Macro,
    }

    pub struct ExprLoop {
        pub attrs: Vec<Attribute>,
        pub label: Option<Label>,
        pub loop_token: KLoop,
        pub body: Block,
    }

    pub struct ExprLit {
        pub attrs: Vec<Attribute>,
        pub lit: Literal,
    }

    pub struct ExprLet {
        pub attrs: Vec<Attribute>,
        pub let_token: KLet,
        pub pat: Box<Pat>,
        pub eq_token: SingleEqual,
        pub expr: Box<Expr>,
    }

    pub struct ExprInfer {
        pub attrs: Vec<Attribute>,
        pub underscore_token: Underscore,
    }

    pub struct ExprIndex {
        pub attrs: Vec<Attribute>,
        pub expr: Box<Expr>,
        pub index: BracketGroupContaining<Box<Expr>>,
    }

    pub struct ExprIf {
        pub attrs: Vec<Attribute>,
        pub if_token: KIf,
        pub cond: Box<Expr>,
        pub then_branch: Block,
        pub else_branch: Option<(KElse, Box<Expr>)>,
    }

    pub struct ExprGroup {
        pub attrs: Vec<Attribute>,
        pub group_token: Group,
        pub expr: Box<Expr>,
    }

    pub struct ExprForLoop {
        pub attrs: Vec<Attribute>,
        pub label: Option<Label>,
        pub for_token: KFor,
        pub pat: Box<Pat>,
        pub in_token: KIn,
        pub expr: Box<Expr>,
        pub body: Block,
    }

    pub struct ExprField {
        pub attrs: Vec<Attribute>,
        pub base: Box<Expr>,
        pub dot_token: Dot,
        pub member: Member,
    }

    pub enum Member {
        Named(Ident),
        Unnamed(Index),
    }

    pub struct Index {
        pub index: LiteralInteger,
    }

    pub struct ExprContinue {
        pub attrs: Vec<Attribute>,
        pub continue_token: KContinue,
        pub label: Option<Lifetime>,
    }

    pub struct ExprConst {
        pub attrs: Vec<Attribute>,
        pub const_token: KConst,
        pub block: Block,
    }

    pub struct ExprClosure {
        pub attrs: Vec<Attribute>,
        pub lifetimes: Option<BoundLifetimes>,
        pub constness: Option<KConst>,
        pub movability: Option<KStatic>,
        pub asyncness: Option<KAsync>,
        pub capture: Option<KMove>,
        pub or1_token: Or,
        pub inputs: CommaDelimitedVec<Pat>,
        pub or2_token: Or,
        pub output: ReturnType,
        pub body: Box<Expr>,
    }

    pub struct ExprCast {
        pub attrs: Vec<Attribute>,
        pub expr: Box<Expr>,
        pub as_token: KAs,
        pub ty: Box<Type>,
    }

    pub struct ExprCall {
        pub attrs: Vec<Attribute>,
        pub func: Box<Expr>,
        pub args: ParenthesisGroupContaining<CommaDelimitedVec<Expr>>,
    }

    pub struct ExprBreak {
        pub attrs: Vec<Attribute>,
        pub break_token: KBreak,
        pub label: Option<Lifetime>,
        pub expr: Option<Box<Expr>>,
    }

    pub struct ExprBlock {
        pub attrs: Vec<Attribute>,
        pub label: Option<Label>,
        pub block: Block,
    }

    pub struct Label {
        pub name: Lifetime,
        pub colon_token: Colon,
    }

    pub struct ExprBinary {
        pub attrs: Vec<Attribute>,
        pub left: Box<Expr>,
        pub op: BinOp,
        pub right: Box<Expr>,
    }

    pub enum BinOp {
        Add(Plus),
        Sub(Minus),
        Mul(Star),
        Div(Slash),
        Rem(Percent),
        And(AndAnd),
        Or(OrOr),
        BitXor(Caret),
        BitAnd(And),
        BitOr(Or),
        Shl(Shl),
        Shr(Shr),
        Eq(Equal),
        Lt(Lt),
        Le(Le),
        Ne(NotEqual),
        Ge(Ge),
        Gt(Gt),
        AddAssign(PlusEq),
        SubAssign(MinusEq),
        MulAssign(StarEq),
        DivAssign(SlashEq),
        RemAssign(PercentEq),
        BitXorAssign(CaretEq),
        BitAndAssign(AndEq),
        BitOrAssign(OrEq),
        ShlAssign(ShlEq),
        ShrAssign(ShrEq),
    }

    pub struct ExprAwait {
        pub attrs: Vec<Attribute>,
        pub base: Box<Expr>,
        pub dot_token: Dot,
        pub await_token: KAwait,
    }

    pub struct ExprAssign {
        pub attrs: Vec<Attribute>,
        pub left: Box<Expr>,
        pub eq_token: SingleEqual,
        pub right: Box<Expr>,
    }

    pub struct ExprAsync {
        pub attrs: Vec<Attribute>,
        pub async_token: KAsync,
        pub capture: Option<KMove>,
        pub block: Block,
    }

    pub struct ExprArray {
        pub attrs: Vec<Attribute>,
        pub elems: BracketGroupContaining<CommaDelimitedVec<Expr>>,
    }

    pub struct Block {
        pub stmts: BraceGroupContaining<Vec<Stmt>>,
    }

    pub enum Stmt {
        Local(Local),
        Item(Item),
        Expr(Expr, Option<Semicolon>),
        Macro(StmtMacro),
    }

    pub struct StmtMacro {
        pub attrs: Vec<Attribute>,
        pub mac: Macro,
        pub semi_token: Option<Semicolon>,
    }

    pub enum Item {
        Const(ItemConst),
        Enum(ItemEnum),
        ExternCrate(ItemExternCrate),
        Fn(ItemFn),
        ForeignMod(ItemForeignMod),
        Impl(ItemImpl),
        Macro(ItemMacro),
        Mod(ItemMod),
        Static(ItemStatic),
        Struct(ItemStruct),
        Trait(ItemTrait),
        TraitAlias(ItemTraitAlias),
        Type(ItemType),
        Union(ItemUnion),
        Use(ItemUse),
        Verbatim(TokenStream),
    }

    pub struct ItemUse {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub use_token: KUse,
        pub leading_colon: Option<PathSep>,
        pub tree: UseTree,
        pub semi_token: Semicolon,
    }

    pub enum UseTree {
        Path(UsePath),
        Name(UseName),
        Rename(UseRename),
        Glob(UseGlob),
        Group(UseGroup),
    }

    pub struct UsePath {
        pub ident: Ident,
        pub colon2_token: PathSep,
        pub tree: Box<UseTree>,
    }

    pub struct UseRename {
        pub ident: Ident,
        pub as_token: KAs,
        pub rename: Ident,
    }

    pub struct UseName {
        pub ident: Ident,
    }

    pub struct UseGlob {
        pub star_token: Star,
    }

    pub struct UseGroup {
        pub items: BraceGroupContaining<CommaDelimitedVec<UseTree>>,
    }

    pub struct ItemUnion {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub union_token: KUnion,
        pub ident: Ident,
        pub generics: Generics,
        pub fields: FieldsNamed,
    }

    pub struct ItemType {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub type_token: Type,
        pub ident: Ident,
        pub generics: Generics,
        pub eq_token: SingleEqual,
        pub ty: Box<Type>,
        pub semi_token: Semicolon,
    }

    pub struct ItemTraitAlias {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub trait_token: KTrait,
        pub ident: Ident,
        pub generics: Generics,
        pub eq_token: SingleEqual,
        pub bounds: DelimitedVec<TypeParamBound, Plus, TrailingDelimiter::Forbidden>,
        pub semi_token: Semicolon,
    }

    pub struct ItemTrait {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub unsafety: Option<KUnsafe>,
        pub auto_token: Option<KAuto>,
        pub restriction: Option<ImplRestriction>,
        pub trait_token: KTrait,
        pub ident: Ident,
        pub generics: Generics,
        pub colon_token: Option<Colon>,
        pub supertraits: DelimitedVec<TypeParamBound, Plus, TrailingDelimiter::Forbidden>,
        pub items: BraceGroupContaining<Vec<TraitItem>>,
    }

    pub enum ImplRestriction {}

    pub enum TraitItem {
        Const(TraitItemConst),
        Fn(TraitItemFn),
        Type(TraitItemType),
        Macro(TraitItemMacro),
        Verbatim(TokenStream),
    }

    pub struct TraitItemType {
        pub attrs: Vec<Attribute>,
        pub type_token: Type,
        pub ident: Ident,
        pub generics: Generics,
        pub colon_token: Option<Colon>,
        pub bounds: DelimitedVec<TypeParamBound, Plus, TrailingDelimiter::Forbidden>,
        pub default: Option<(SingleEqual, Type)>,
        pub semi_token: Semicolon,
    }

    pub struct TraitItemMacro {
        pub attrs: Vec<Attribute>,
        pub mac: Macro,
        pub semi_token: Option<Semicolon>,
    }

    pub struct TraitItemFn {
        pub attrs: Vec<Attribute>,
        pub sig: Signature,
        pub default: Option<Block>,
        pub semi_token: Option<Semicolon>,
    }

    pub struct TraitItemConst {
        pub attrs: Vec<Attribute>,
        pub const_token: KConst,
        pub ident: Ident,
        pub generics: Generics,
        pub colon_token: Colon,
        pub ty: Type,
        pub default: Option<(SingleEqual, Expr)>,
        pub semi_token: Semicolon,
    }

    pub struct ItemStruct {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub struct_token: KStruct,
        pub ident: Ident,
        pub generics: Generics,
        pub fields: Fields,
        pub semi_token: Option<Semicolon>,
    }

    pub struct ItemStatic {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub static_token: KStatic,
        pub mutability: StaticMutability,
        pub ident: Ident,
        pub colon_token: Colon,
        pub ty: Box<Type>,
        pub eq_token: SingleEqual,
        pub expr: Box<Expr>,
        pub semi_token: Semicolon,
    }

    pub struct ItemMod {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub unsafety: Option<KUnsafe>,
        pub mod_token: KMod,
        pub ident: Ident,
        pub content: Option<BraceGroupContaining<Vec<Item>>>,
        pub semi: Option<Semicolon>,
    }

    pub struct ItemMacro {
        pub attrs: Vec<Attribute>,
        pub ident: Option<Ident>,
        pub mac: Macro,
        pub semi_token: Option<Semicolon>,
    }

    pub struct ItemImpl {
        pub attrs: Vec<Attribute>,
        pub defaultness: Option<KDefault>,
        pub unsafety: Option<KUnsafe>,
        pub impl_token: KImpl,
        pub generics: Generics,
        pub trait_: Option<(Option<Bang>, Path, KFor)>,
        pub self_ty: Box<Type>,
        pub items: BraceGroupContaining<Vec<ImplItem>>,
    }

    pub enum ImplItem {
        Const(ImplItemConst),
        Fn(ImplItemFn),
        Type(ImplItemType),
        Macro(ImplItemMacro),
        Verbatim(TokenStream),
    }

    pub struct ImplItemMacro {
        pub attrs: Vec<Attribute>,
        pub mac: Macro,
        pub semi_token: Option<Semicolon>,
    }

    pub struct ImplItemConst {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub defaultness: Option<KDefault>,
        pub const_token: KConst,
        pub ident: Ident,
        pub generics: Generics,
        pub colon_token: Colon,
        pub ty: Type,
        pub eq_token: SingleEqual,
        pub expr: Expr,
        pub semi_token: Semicolon,
    }

    pub struct ImplItemFn {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub defaultness: Option<KDefault>,
        pub sig: Signature,
        pub block: Block,
    }

    pub struct ImplItemType {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub defaultness: Option<KDefault>,
        pub type_token: KType,
        pub ident: Ident,
        pub generics: Generics,
        pub eq_token: SingleEqual,
        pub ty: Type,
        pub semi_token: Semicolon,
    }

    pub struct ItemForeignMod {
        pub attrs: Vec<Attribute>,
        pub unsafety: Option<KUnsafe>,
        pub abi: Abi,
        pub items: BraceGroupContaining<Vec<ForeignItem>>,
    }

    pub enum ForeignItem {
        Fn(ForeignItemFn),
        Static(ForeignItemStatic),
        Type(ForeignItemType),
        Macro(ForeignItemMacro),
        Verbatim(TokenStream),
    }

    pub struct ForeignItemMacro {
        pub attrs: Vec<Attribute>,
        pub mac: Macro,
        pub semi_token: Option<Semicolon>,
    }

    pub struct ForeignItemType {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub type_token: Type,
        pub ident: Ident,
        pub generics: Generics,
        pub semi_token: Semicolon,
    }

    pub struct ForeignItemFn {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub sig: Signature,
        pub semi_token: Semicolon,
    }

    pub struct ForeignItemStatic {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub static_token: KStatic,
        pub mutability: StaticMutability,
        pub ident: Ident,
        pub colon_token: Colon,
        pub ty: Box<Type>,
        pub semi_token: Semicolon,
    }

    pub enum StaticMutability {
        Mut(KMut),
        None(),
    }

    pub struct ItemFn {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub sig: Signature,
        pub block: Box<Block>,
    }

    pub struct ItemExternCrate {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub extern_token: KExtern,
        pub crate_token: KCrate,
        pub ident: Ident,
        pub rename: Option<(KAs, Ident)>,
        pub semi_token: Semicolon,
    }

    pub struct ItemConst {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub const_token: KConst,
        pub ident: Ident,
        pub generics: Generics,
        pub colon_token: Colon,
        pub ty: Box<Type>,
        pub eq_token: SingleEqual,
        pub expr: Box<Expr>,
        pub semi_token: Semicolon,
    }

    pub struct ItemEnum {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub enum_token: KEnum,
        pub ident: Ident,
        pub generics: Generics,
        pub variants: BraceGroupContaining<CommaDelimitedVec<Variant>>,
    }

    pub struct Variant {
        pub attrs: Vec<Attribute>,
        pub ident: Ident,
        pub fields: Fields,
        pub discriminant: Option<(SingleEqual, Expr)>,
    }

    pub enum Fields {
        Named(FieldsNamed),
        Unnamed(FieldsUnnamed),
        Unit(),
    }

    pub struct FieldsNamed {
        pub named: BraceGroupContaining<CommaDelimitedVec<Field>>,
    }

    pub struct FieldsUnnamed {
        pub unnamed: ParenthesisGroupContaining<CommaDelimitedVec<Field>>,
    }

    pub struct Field {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub mutability: FieldMutability,
        pub ident: Option<Ident>,
        pub colon_token: Option<Colon>,
        pub ty: Type,
    }

    pub enum FieldMutability {
        None(),
    }

    pub struct Local {
        pub attrs: Vec<Attribute>,
        pub let_token: KLet,
        pub pat: Pat,
        pub init: Option<LocalInit>,
        pub semi_token: Semicolon,
    }

    pub struct LocalInit {
        pub eq_token: SingleEqual,
        pub expr: Box<Expr>,
        pub diverge: Option<(KElse, Box<Expr>)>,
    }

    pub enum Pat {
        Const(PatConst),
        Ident(PatIdent),
        Lit(PatLit),
        Macro(PatMacro),
        Or(PatOr),
        Paren(PatParen),
        Path(PatPath),
        Range(PatRange),
        Reference(PatReference),
        Rest(PatRest),
        Slice(PatSlice),
        Struct(PatStruct),
        Tuple(PatTuple),
        TupleStruct(PatTupleStruct),
        Type(PatType),
        Wild(PatWild),
        Verbatim(TokenStream),
    }

    pub type PatConst = ExprConst;
    pub type PatLit = ExprLit;
    pub type PatMacro = ExprMacro;
    pub type PatPath = ExprPath;
    pub type PatRange = ExprRange;

    pub struct PatWild {
        pub attrs: Vec<Attribute>,
        pub underscore_token: Underscore,
    }

    pub struct PatTupleStruct {
        pub attrs: Vec<Attribute>,
        pub qself: Option<QSelf>,
        pub path: Path,
        pub elems: BracketGroupContaining<CommaDelimitedVec<Pat>>,
    }

    pub struct PatTuple {
        pub attrs: Vec<Attribute>,
        pub elems: BracketGroupContaining<CommaDelimitedVec<Pat>>,
    }

    pub struct PatStruct {
        pub attrs: Vec<Attribute>,
        pub qself: Option<QSelf>,
        pub path: Path,
        pub content: BraceGroupContaining<PatStructContent>,
    }

    pub struct FieldPat {
        pub attrs: Vec<Attribute>,
        pub member: Member,
        pub colon_token: Option<Colon>,
        pub pat: Box<Pat>,
    }

    pub struct PatStructContent {
        pub fields: CommaDelimitedVec<FieldPat>,
        pub rest: Option<PatRest>,
    }

    pub struct PatSlice {
        pub attrs: Vec<Attribute>,
        pub elems: BracketGroupContaining<CommaDelimitedVec<Pat>>,
    }

    pub struct PatRest {
        pub attrs: Vec<Attribute>,
        pub dot2_token: DotDot,
    }

    pub struct PatReference {
        pub attrs: Vec<Attribute>,
        pub and_token: And,
        pub mutability: Option<KMut>,
        pub pat: Box<Pat>,
    }

    pub struct PatParen {
        pub attrs: Vec<Attribute>,
        pub pat: ParenthesisGroupContaining<Box<Pat>>,
    }

    pub struct PatOr {
        pub attrs: Vec<Attribute>,
        pub leading_vert: Option<Or>,
        pub cases: DelimitedVec<Pat, Or, TrailingDelimiter::Forbidden>,
    }

    pub struct PatIdent {
        pub attrs: Vec<Attribute>,
        pub by_ref: Option<KRef>,
        pub mutability: Option<KMut>,
        pub ident: Ident,
        pub subpat: Option<(At, Box<Pat>)>,
    }

    pub struct DeriveInput {
        pub attrs: Vec<Attribute>,
        pub vis: Visibility,
        pub ident: Ident,
        pub generics: Generics,
        pub data: Data,
    }

    pub enum Data {
        Struct(DataStruct),
        Enum(DataEnum),
        Union(DataUnion),
    }

    pub struct DataStruct {
        pub struct_token: KStruct,
        pub fields: Fields,
        pub semi_token: Option<Semicolon>,
    }

    pub struct DataEnum {
        pub enum_token: KEnum,
        pub variants: BraceGroupContaining<CommaDelimitedVec<Variant>>,
    }

    pub struct DataUnion {
        pub union_token: KUnion,
        pub fields: FieldsNamed,
    }

}

#[derive(Debug)]
pub struct File {
    pub shebang: Option<String>,
    pub attrs: Vec<Attribute>,
    pub items: Vec<Item>,
}

impl FromStr for File {
    type Err = Error;

    fn from_str(mut content: &str) -> Result<Self> {
        // Strip the BOM if it is present
        const BOM: &str = "\u{feff}";
        if content.starts_with(BOM) {
            content = &content[BOM.len()..];
        }

        let mut shebang = None;
        if content.starts_with("#!") {
            let rest = crate::whitespace::skip(&content[2..]);
            if !rest.starts_with('[') {
                if let Some(idx) = content.find('\n') {
                    shebang = Some(content[..idx].to_string());
                    content = &content[idx..];
                } else {
                    shebang = Some(content.to_string());
                    content = "";
                }
            }
        }

        let mut tokens = content.to_token_iter();
        let mut file: File = File::parse(&mut tokens)?;
        file.shebang = shebang;
        Ok(file)
    }
}

impl Parser for File {
    fn parser(tokens: &mut TokenIter) -> Result<Self> {
        Ok(Self {
            shebang: None,
            attrs: tokens.parse()?,
            items: tokens.parse()?,
        })
    }
}

impl ToTokens for File {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        if let Some(shebang) = &self.shebang {
            shebang.to_tokens(tokens);
        }
        self.attrs.to_tokens(tokens);
        self.items.to_tokens(tokens);
    }
}

impl MacroContent {
    pub fn group(&self) -> &Group {
        match self {
            MacroContent::Paren(p) => &p.0,
            MacroContent::Brace(b) => &b.0,
            MacroContent::Bracket(b) => &b.0,
        }
    }
}

impl TraitBound {
    pub fn content(&self) -> &TraitBoundContent {
        match self {
            TraitBound::Paren(p) => &p.content,
            TraitBound::Bare(b) => b,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn parse_visibility() {
        assert_tokens_eq!(Visibility::Public(KPub::default()), "pub")
    }

    #[test]
    fn parse_attribute() {
        assert_tokens_eq!(
            Attribute {
                style: AttrStyle::Outer(Pound::default()),
                meta: BracketGroupContaining::new(Meta::Path(Path {
                    leading: None,
                    path: PathSepDelimitedVec::from_iter([Ident::new("foo", Span::call_site())]),
                })),
            },
            "#[foo]",
        );

        assert_tokens_eq!(
            Attribute {
                style: AttrStyle::Inner(PoundBang::default()),
                meta: BracketGroupContaining::new(Meta::List(MetaList {
                    path: Path::parse(&mut "foo".into_token_iter()).unwrap(),
                    content: MacroContent::Paren(ParenthesisGroup(Group::new(
                        Delimiter::Parenthesis,
                        "bar".into_token_stream()
                    )))
                })),
            },
            r"#![foo(bar)]",
        );
    }

    #[test]
    fn parses_visibility() {
        assert_parses::<Visibility>("pub");
        assert_parses::<Visibility>("pub(crate)");
        assert_parses::<Visibility>("pub(super)");
        assert_parses::<Visibility>("pub(foo)");
        assert_parses::<Visibility>("pub(foo::bar)");
        assert_parses::<Visibility>("");
    }

    #[test]
    fn parses_function() {
        assert_parses::<ItemFn>("fn foo() {}");
    }

    #[test]
    fn parses_struct() {
        assert_parses::<ItemStruct>("struct Foo {}");
    }

    #[test]
    fn parses_enum() {
        assert_parses::<ItemEnum>("enum Foo {}");
    }

    #[test]
    fn parses_self() {
        let file = File::from_str(include_str!("lib.rs"));
        assert_matches!(file, Ok(_));
    }

    #[track_caller]
    fn assert_parses<T: Parse + std::fmt::Debug>(s: &str) {
        let mut tokens = s.to_token_iter();
        let result = T::parse(&mut tokens);
        assert_matches!(result, Ok(_));
        assert_matches!(tokens.next(), None, "Parser did not consume all tokens");
    }
}
