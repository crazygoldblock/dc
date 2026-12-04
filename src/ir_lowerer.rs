use std::collections::HashMap;
use std::fmt::{self, Debug, Formatter};

use crate::arena::{Arena, VecArena};
use crate::parser::{ASTbinaryOperator, ASTfunction, ASTunaryOperator, Expression, Statement, Struct, Type, Union};

#[derive(Debug)]
pub struct IRfunction<'b> {
    pub paramaters_count: u16,
    pub blocks: &'b [Block<'b>],
    pub stack_size: u32,
}
pub struct Block<'b> {
    pub instructions: VecArena<'b, Instruction<'b>>,
}
impl<'a> Debug for Block<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("\nBlock - instructions: [\n")?;

        for e in self.instructions.array() {
            writeln!(f, "    {:?},", e)?;
        }
        f.write_str("]")
    }
}
#[derive(Debug)]
pub enum Instruction<'b> {
    Immediate{
        destination: u32,
        value: u64,
        size: Size,
    },
    ImmediateFloat{
        long: bool,
        destination: u32,
        value: f64,
    },
    Load{
        size: Size,
        destination: u32,
        address: u32,
    },
    Store{
        size: Size,
        source: u32,
        address: u32,
    },
    BinaryOperation{
        size: Size,
        operation: IRbinaryOperator,
        destination: u32,
        left: u32,
        right: u32,
    },
    Call(&'b ( 
        &'b [u8],
        &'b [u32],
        Option<(u32, Size)>),
    ),
    Return{
        value: Option<(u32, Size)>,
    },
    Branch{
        condition: u32,
        label: i32,
    },
    Jump{
        label: i32,
    },
    ExtendTruncate{
        typ: ExtTruncType,
        source: u32,
        from_size: Size,
        destination: u32,
        to_size: Size,
    },
    Convert{
        typ: ConvertType,
        source: u32,
        from_size: Size,
        destination: u32,
        to_size: Size,
    },
    Move{
        size: Size,
        source: u32,
        destination: u32,
    },
    AddrOf{
        source: u32,
        destination: u32,
    },
}
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Size {
    S8 = 1,
    S16 = 2,
    S32 = 4,
    S64 = 8,
}
impl Size {
    pub fn to_offset(&self) -> u64 {
        match self {
            Size::S8 => 1,
            Size::S16 => 2,
            Size::S32 => 4,
            Size::S64 => 8,
        }
    }
}
#[derive(Debug)]
pub enum ConvertType {
    FloatToUnsigned,
    FloatToSigned,

    SignedToFloat,
    UnsignedToFloat,
}
#[derive(Debug)]
pub enum ExtTruncType {
    ZeroExtend,
    SignExtend,
    Fextend,

    Truncate,
    Ftruncate,
}
#[derive(Debug)]
pub enum IRbinaryOperator {
    Add,
    Sub,

    Mul,
    Udiv,
    Sdiv,
    Urem,
    Srem,

    And,
    Or,
    Xor,

    Shl,
    ShrZeroFill,
    ShrSignFill,

    Eq,
    NotEq,

    Ugreater,
    UgreaterEq,
    Uless,
    UlessEq,
    Sgreater,
    SgreaterEq,
    Sless,
    SlessEq,

    Feq,
    FnotEq,
    Fgreater,
    FgreaterEq,
    Fless,
    FlessEq,
    
    Fadd,
    Fsub,
    Fmul,
    Fdiv,
    Frem,
}
impl IRbinaryOperator {
    pub fn is_int(&self) -> bool {
        !Self::is_float(&self)
    }
    pub fn is_float(&self) -> bool {
        match self {
            IRbinaryOperator::Feq => true,
            IRbinaryOperator::FnotEq => true,
            IRbinaryOperator::Fgreater => true,
            IRbinaryOperator::FgreaterEq => true,
            IRbinaryOperator::Fless => true,
            IRbinaryOperator::FlessEq => true,
            IRbinaryOperator::Fadd => true,
            IRbinaryOperator::Fsub => true,
            IRbinaryOperator::Fmul => true,
            IRbinaryOperator::Fdiv => true,
            IRbinaryOperator::Frem => true,
            _ => false,
        }
    }
    pub fn is_comparison(&self) -> bool {
        match self {
            IRbinaryOperator::Eq |
            IRbinaryOperator::NotEq |
            IRbinaryOperator::Ugreater |
            IRbinaryOperator::UgreaterEq |
            IRbinaryOperator::Uless |
            IRbinaryOperator::UlessEq |
            IRbinaryOperator::Sgreater |
            IRbinaryOperator::SgreaterEq |
            IRbinaryOperator::Sless |
            IRbinaryOperator::SlessEq |
            IRbinaryOperator::Feq |
            IRbinaryOperator::FnotEq |
            IRbinaryOperator::Fgreater |
            IRbinaryOperator::FgreaterEq |
            IRbinaryOperator::Fless |
            IRbinaryOperator::FlessEq => true,
            _ => false,
        }
    }
}
#[derive(Debug)]
pub enum IRerror<'a> {
    BinaryOperationType{
        operator: ASTbinaryOperator,
        left: RegisterType<'a>,
        right: RegisterType<'a>,
    },
    UnaryOperatorType{
        operator: ASTunaryOperator,
        found: RegisterType<'a>,
    },
    EmptyType,
    ReturnType{
        expected: Option<RegisterType<'a>>,
        found: Option<RegisterType<'a>>,
    },
    ConditionType{
        found: RegisterType<'a>,
    },
    ParameterType{
        expected: RegisterType<'a>,
        found: RegisterType<'a>,
    },
    ArrayElementType{
        expected: RegisterType<'a>,
        found: RegisterType<'a>,
    },
    CastType{
        exp_type: RegisterType<'a>,
        cast_type: RegisterType<'a>,
    },
    CallParametersCount{
        expected: u8,
        found: u8,
    },
    BreakOutsideLoop,
    ContinueOutsideLoop,
    DuplicateVariableName{
        name: &'a[u8],
    },
    DeclarationDestinationType{
        expected: RegisterType<'a>,
        found: RegisterType<'a>,
    },
    LeftsideOpNotDeref,
    VarNameNotFound{
        name: &'a [u8],
    },
    FunctionNotFound{
        name: &'a [u8],
    },
    InvalidType{
        typ: &'a [u8],
    },
    MissignReturn{
        function_name: &'a [u8],
    },
}
pub fn lower_function<'b>(
    arena: &'b Arena,
    function: &ASTfunction,
    functions: &HashMap<Box<[u8]>, ASTfunction>,
    structs: &HashMap<Box<[u8]>, Struct>,
    unions: &HashMap<Box<[u8]>, Union>,
) -> Result<IRfunction<'b>, IRerror<'b>> {
    let mut blocks = arena.vec_capacity(8);
    blocks.push(Block { instructions: arena.vec_capacity(16) });

    let mut variables = arena.vec_capacity(8);
    let mut breaks = arena.vec_capacity(2);
    let mut stack_size = 0;
    let parameters = arena.alloc_array(RegisterType::Bool, function.parameters.len());

    for (i, p) in function.parameters.iter().enumerate() {
        let reg_type = type_to_register(&p.0, arena, structs, unions)?;
        if !reg_type.is_primitive() { panic!(); }
        parameters[i] = reg_type;
        stack_size += 8;
        variables.push((p.1, stack_size, reg_type));
    }
    stack_size += 8;

    let return_type = if let Some(ref ret_t) = function.return_type {
        let reg_type = type_to_register(ret_t, arena, structs, unions)?;
        if !reg_type.is_primitive() { panic!(); }
        Some(reg_type)
    }
    else { None };

    for s in function.body {
        lower_statement(s, arena, &mut stack_size, &mut blocks, &mut variables, return_type, None, functions, &mut breaks, structs, unions)?;
    }

    if !matches!(function.body.last().expect("body is not empty"), Statement::Return{value:_}) {
        if function.return_type.is_some() {
            return Err(IRerror::MissignReturn { function_name: arena.alloc_slice(function.name) });
        }
        else {
            lower_statement(&Statement::Return { value: None }, arena, &mut stack_size, &mut blocks, &mut variables, return_type, None, functions, &mut breaks, structs, unions)?;
        }
    }

    if breaks.len() > 0 {
        return Err(IRerror::BreakOutsideLoop);
    }

    return Ok(IRfunction {
        paramaters_count: parameters.len() as u16,
        blocks: blocks.array(),
        stack_size,
    });
}
fn lower_expression<'a, 'b, 'c>(
    expression: &Expression, 
    arena: &'c Arena, 
    stack_size: &mut u32, 
    instructions: &mut VecArena<'c, Instruction<'c>>,
    variables: &mut VecArena<(&'a [u8], u32, RegisterType<'c>)>,
    functions: &HashMap<Box<[u8]>, ASTfunction>,
    structs: &HashMap<Box<[u8]>, Struct>,
    unions: &HashMap<Box<[u8]>, Union>,
) -> Result<Option<(u32, RegisterType<'c>)>, IRerror<'c>> {

    match expression {
        Expression::Integer{ typ, value } => {
            let typ = type_to_register(&Type::Name(typ.as_bytes()), arena, structs, unions)?;
            stack_push(stack_size, typ.size());
            instructions.push(Instruction::Immediate { destination: *stack_size, value: *value, size: typ.size() });
            return Ok(Some((*stack_size, typ)));
        },
        Expression::Float{ long, value} => {
            let typ_r = if *long { RegisterType::F64 } else { RegisterType::F32 };
            stack_push(stack_size, typ_r.size());
            instructions.push(Instruction::ImmediateFloat { long: *long, destination: *stack_size, value: *value });
            return Ok(Some((*stack_size, typ_r)));
        },
        Expression::Bool(b) => {
            stack_push(stack_size, Size::S8);
            instructions.push(Instruction::Immediate { destination: *stack_size, value: *b as u64, size: Size::S8 });
            return Ok(Some((*stack_size, RegisterType::Bool)));
        },
        Expression::Name(n) => {
            let (_, offset, reg) = variables.array().iter().rev().find(|x| &x.0 == n).ok_or(IRerror::VarNameNotFound { name: arena.alloc_slice(n) })?;

            let size = reg.byte_offset(arena, structs, unions)? as u32; 
            stack_push_struct(stack_size, size, reg.align(arena, structs, unions)? as u32);
            memcpy_stack(instructions, *offset, *stack_size, size);
            return Ok(Some((*stack_size, *reg)));
        },
        Expression::BinaryOperator { operator, left, right } => {
            let (left_offset, left_type) = lower_expression(left, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;

            let (mut right_offset, right_type) = lower_expression(right, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;

            let op = match operator {
                ASTbinaryOperator::Add => {
                    if left_type.is_ptr() && right_type.is_int() && right_type.size() == Size::S64 {
                        stack_push(stack_size, Size::S64);
                        let RegisterType::Ptr( elem_reg ) = left_type else { panic!() };
                        instructions.push(Instruction::Immediate { destination: *stack_size, value: elem_reg.byte_offset(arena, structs, unions)? as u64, size: Size::S64 });
                           
                        instructions.push(Instruction::BinaryOperation { 
                            size: Size::S64, 
                            operation: IRbinaryOperator::Mul, 
                            destination: *stack_size, 
                            left: *stack_size, 
                            right: right_offset, 
                        });
                        right_offset = *stack_size;
                        (IRbinaryOperator::Add, left_type, Size::S64)
                    }
                    else {
                        if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() {
                            return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Add, left: left_type, right: right_type });
                        }

                        let op = match left_type.is_float() {
                            true => IRbinaryOperator::Fadd,
                            false => IRbinaryOperator::Add,
                        };
                        (op, left_type, left_type.size())
                    }
                },
                ASTbinaryOperator::Sub => {
                    if left_type.is_ptr() && right_type.is_int() && right_type.size() == Size::S64 {
                        stack_push(stack_size, Size::S64);
                        let RegisterType::Ptr( elem_reg ) = left_type else { panic!() };
                        instructions.push(Instruction::Immediate { destination: *stack_size, value: elem_reg.byte_offset(arena, structs, unions)? as u64, size: Size::S64 });
                           
                        instructions.push(Instruction::BinaryOperation { 
                            size: Size::S64, 
                            operation: IRbinaryOperator::Mul, 
                            destination: *stack_size, 
                            left: *stack_size, 
                            right: right_offset, 
                        });
                        right_offset = *stack_size;
                        (IRbinaryOperator::Sub, left_type, Size::S64)
                    }
                    else {
                        if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() {
                            return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Add, left: left_type, right: right_type });
                        }

                        let op = match left_type.is_float() {
                            true => IRbinaryOperator::Fsub,
                            false => IRbinaryOperator::Sub,
                        };
                        let size = left_type.size();
                        (op, left_type, size)
                    }
                },
                ASTbinaryOperator::Mul => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Mul, left: left_type, right: right_type });
                    }

                    let op = match left_type.is_float() {
                        true => IRbinaryOperator::Fmul,
                        false => IRbinaryOperator::Mul,
                    };
                    let size = left_type.size();
                    (op, left_type, size)
                },
                ASTbinaryOperator::Div => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Div, left: left_type, right: right_type });
                    }

                    let op = match (left_type.is_float(), left_type.is_signed()) {
                        (true, _) => IRbinaryOperator::Fdiv,
                        (false, true) => IRbinaryOperator::Sdiv,
                        (false, false) => IRbinaryOperator::Udiv,
                    };
                    let size = left_type.size();
                    (op, left_type, size)
                },
                ASTbinaryOperator::Rem => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Rem, left: left_type, right: right_type });
                    }

                    let op = match (left_type.is_float(), left_type.is_signed()) {
                        (true, _) => IRbinaryOperator::Frem,
                        (false, true) => IRbinaryOperator::Srem,
                        (false, false) => IRbinaryOperator::Urem,
                    };
                    let size = left_type.size();
                    (op, left_type, size)
                },
                ASTbinaryOperator::And => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() || left_type.is_float() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::And, left: left_type, right: right_type });
                    }
                    let size = left_type.size();
                    (IRbinaryOperator::And, left_type, size)
                },
                ASTbinaryOperator::Xor => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() || left_type.is_float() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Xor, left: left_type, right: right_type });
                    }
                    let size = left_type.size();
                    (IRbinaryOperator::Xor, left_type, size)
                },
                ASTbinaryOperator::Or => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() || left_type.is_float() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Or, left: left_type, right: right_type });
                    }
                    let size = left_type.size();
                    (IRbinaryOperator::Or, left_type, size)
                },
                ASTbinaryOperator::Shl => {
                    if !right_type.is_unsigned() || !left_type.is_int() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Shl, left: left_type, right: right_type });
                    }
                    let size = left_type.size();
                    (IRbinaryOperator::Shl, left_type, size)
                },
                ASTbinaryOperator::Shr => {
                    if !right_type.is_unsigned() || !left_type.is_int() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Shl, left: left_type, right: right_type });
                    }

                    let op = match left_type.is_signed() {
                        true => IRbinaryOperator::ShrSignFill,
                        false => IRbinaryOperator::ShrZeroFill,
                    };
                    let size = left_type.size();
                    (op, left_type, size)
                },
                ASTbinaryOperator::LogicalAnd => {
                    if left_type != RegisterType::Bool || right_type != RegisterType::Bool {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::LogicalAnd, left: left_type, right: right_type });
                    }
                    let size = left_type.size();
                    (IRbinaryOperator::And, left_type, size)
                },
                ASTbinaryOperator::LogicalOr => {
                    if left_type != RegisterType::Bool || right_type != RegisterType::Bool {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::LogicalOr, left: left_type, right: right_type });
                    }
                    let size = left_type.size();
                    (IRbinaryOperator::Or, left_type, size)
                },
                ASTbinaryOperator::Less => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Less, left: left_type, right: right_type });
                    }

                    let op = match (left_type.is_float(), left_type.is_signed()) {
                        (true, _) => IRbinaryOperator::Fless,
                        (false, true) => IRbinaryOperator::Sless,
                        (false, false) => IRbinaryOperator::Uless,
                    };
                    (op, RegisterType::Bool, left_type.size())
                },
                ASTbinaryOperator::LessEq => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::LessEq, left: left_type, right: right_type });
                    }

                    let op = match (left_type.is_float(), left_type.is_signed()) {
                        (true, _) => IRbinaryOperator::FlessEq,
                        (false, true) => IRbinaryOperator::SlessEq,
                        (false, false) => IRbinaryOperator::UlessEq,
                    };
                    (op, RegisterType::Bool, left_type.size())
                },
                ASTbinaryOperator::Greater => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Greater, left: left_type, right: right_type });
                    }

                    let op = match (left_type.is_float(), left_type.is_signed()) {
                        (true, _) => IRbinaryOperator::Fgreater,
                        (false, true) => IRbinaryOperator::Sgreater,
                        (false, false) => IRbinaryOperator::Ugreater,
                    };
                    (op, RegisterType::Bool, left_type.size())
                },
                ASTbinaryOperator::GreaterEq => {
                    if left_type != right_type || left_type == RegisterType::Bool || left_type.is_ptr() {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::GreaterEq, left: left_type, right: right_type });
                    }

                    let op = match (left_type.is_float(), left_type.is_signed()) {
                        (true, _) => IRbinaryOperator::FgreaterEq,
                        (false, true) => IRbinaryOperator::SgreaterEq,
                        (false, false) => IRbinaryOperator::UgreaterEq,
                    };
                    (op, RegisterType::Bool, left_type.size())
                },
                ASTbinaryOperator::Eq => {
                    if left_type != right_type {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Eq, left: left_type, right: right_type });
                    }

                    let op = match left_type.is_float() {
                        true => IRbinaryOperator::Feq,
                        false => IRbinaryOperator::Eq,
                    };
                    (op, RegisterType::Bool, left_type.size())
                },
                ASTbinaryOperator::NotEq => {
                    if left_type != right_type {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::NotEq, left: left_type, right: right_type });
                    }

                    let op = match left_type.is_float() {
                        true => IRbinaryOperator::FnotEq,
                        false => IRbinaryOperator::NotEq,
                    };
                    (op, RegisterType::Bool, left_type.size())
                },
                ASTbinaryOperator::Index => {
                    if !left_type.is_ptr() || !right_type.is_int() || right_type.size() != Size::S64 {
                        return Err(IRerror::BinaryOperationType { operator: ASTbinaryOperator::Index, left: left_type, right: right_type });
                    }
                    let RegisterType::Ptr( element_reg ) = left_type else { panic!(); };
                    let element_size = element_reg.byte_offset(arena, structs, unions)? as u32;

                    stack_push(stack_size, Size::S64);
                    instructions.push(Instruction::Immediate { destination: *stack_size, value: element_size as u64, size: Size::S64 });
                           
                    instructions.push(Instruction::BinaryOperation { 
                        size: Size::S64, 
                        operation: IRbinaryOperator::Mul, 
                        destination: *stack_size, 
                        left: *stack_size, 
                        right: right_offset, 
                    });

                    instructions.push(Instruction::BinaryOperation { 
                        size: Size::S64, 
                        operation: IRbinaryOperator::Add, 
                        destination: *stack_size, 
                        left: left_offset, 
                        right: *stack_size, 
                    });
                    let ptr_offset = *stack_size;
                    stack_push_struct(stack_size, element_size, element_reg.align(arena, structs, unions)? as u32);
                    let dest_offset = *stack_size;

                    if element_reg.is_primitive() {
                        instructions.push(Instruction::Load { size: element_reg.size(), destination: dest_offset, address: ptr_offset });
                    }
                    else {
                        memcpy_load(instructions, stack_size, ptr_offset, dest_offset, element_size);
                    }
                    return Ok(Some((dest_offset, *element_reg)));
                },
            };

            stack_push(stack_size, op.2);

            instructions.push(Instruction::BinaryOperation { 
                size: op.2, 
                operation: op.0, 
                destination: *stack_size, 
                left: left_offset, 
                right: right_offset, 
            });
            return Ok(Some((*stack_size, op.1)));
        },
        Expression::UnaryOperator { operator, expr } => {
            match operator {
                ASTunaryOperator::Sub => {
                    let (offset, typ) = lower_expression(expr, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;
                    if !typ.is_int() && !typ.is_float() {
                        return Err(IRerror::UnaryOperatorType { operator: ASTunaryOperator::Sub, found: typ });
                    } 
                    let size = typ.size();
                    stack_push(stack_size, size);
                    if typ.is_int() {
                        instructions.push(Instruction::Immediate { destination: *stack_size, value: 0, size });
                    }
                    else {
                        instructions.push(Instruction::ImmediateFloat { long: typ.size() == Size::S64, destination: *stack_size, value: 0.0 });
                    }
                    
                    instructions.push(Instruction::BinaryOperation { 
                        size, 
                        operation: if typ.is_int() {IRbinaryOperator::Sub} else {IRbinaryOperator::Fsub}, 
                        destination: *stack_size, 
                        left: *stack_size, 
                        right: offset,
                    });
                    return Ok(Some((*stack_size, typ)));
                },
                ASTunaryOperator::Not => {
                    let (offset, typ) = lower_expression(expr, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;
                    if !typ.is_int() {
                        return Err(IRerror::UnaryOperatorType { operator: ASTunaryOperator::Not, found: typ });
                    } 
                    let size = typ.size();
                    stack_push(stack_size, size);
                    instructions.push(Instruction::Immediate { destination: *stack_size, value: 1u64.wrapping_shl(size as u32)-1, size });
                    instructions.push(Instruction::BinaryOperation { 
                        size, 
                        operation: IRbinaryOperator::Xor, 
                        destination: *stack_size, 
                        left: offset, 
                        right: *stack_size,
                    });
                    return Ok(Some((*stack_size, typ)));
                },
                ASTunaryOperator::Invert => {
                    let (offset, typ) = lower_expression(expr, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;
                    if typ != RegisterType::Bool {
                        return Err(IRerror::UnaryOperatorType { operator: ASTunaryOperator::Invert, found: typ });
                    } 
                    stack_push(stack_size, typ.size());
                    instructions.push(Instruction::Immediate { destination: *stack_size, value: 1, size: typ.size() });
                    instructions.push(Instruction::BinaryOperation { 
                        size: Size::S8, 
                        operation: IRbinaryOperator::Xor, 
                        destination: *stack_size, 
                        left: offset, 
                        right: *stack_size,
                    });
                    return Ok(Some((*stack_size, typ)));
                },
                ASTunaryOperator::Dereference => {
                    let (offset, typ) = lower_expression(expr, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;
                    if let RegisterType::Ptr(prim) = typ {
                        let size = prim.byte_offset(arena, structs, unions)? as u32;
                        stack_push_struct(stack_size, size, prim.align(arena, structs, unions)? as u32);
                        let result_offset = *stack_size;

                        if prim.is_primitive() {
                            instructions.push(Instruction::Load { size: prim.size(), destination: result_offset, address: offset });
                        }
                        else {
                            memcpy_load(instructions, stack_size, offset, result_offset, size);
                        }
                        return Ok(Some((result_offset, *prim)));
                    }
                    else { 
                        return Err(IRerror::UnaryOperatorType { operator: ASTunaryOperator::Dereference, found: typ });
                    }
                },
                ASTunaryOperator::Address => {
                    let mut expr = expr;
                    let mut fields_rec = arena.vec_capacity(4);

                    while let Expression::Field { expr: expr_inner, field: field_inner } = expr {
                        fields_rec.push(*field_inner);
                        expr = expr_inner;
                    }

                    if let Expression::Name(n) = expr {
                        let (_, n_offset, n_reg) = variables.array().iter().find(|x| x.0 == *n).unwrap();
                        if !n_reg.is_ptr() || fields_rec.len() == 0 {
                            let (field_offset, field_reg) = fields_offset(*n_reg, fields_rec.array(), arena, structs, unions)?;
                            stack_push(stack_size, Size::S64);
                            instructions.push(Instruction::AddrOf { source: *n_offset + field_offset as u32, destination: *stack_size });
                            let typ = RegisterType::Ptr(arena.alloc(field_reg));
                            return Ok(Some((*stack_size, typ)));
                        }
                    }

                    let index = if let Expression::BinaryOperator { operator, left, right } = expr {
                        if *operator != ASTbinaryOperator::Index { panic!(); }
                        let index = lower_expression(*right, arena, stack_size, instructions, variables, functions, structs, unions)?;
                        let Some((index_offset, index_reg)) = index else { panic!() };
                        
                        if !index_reg.is_int() || index_reg.size() != Size::S64 { panic!(); }
                        expr = left;
                        Some(index_offset)
                    } else { None };
                    
                    let res = lower_expression(expr, arena, stack_size, instructions, variables, functions, structs, unions)?;
                    let Some((res_offset, res_reg)) = res else { return Err(IRerror::EmptyType) };
                    let RegisterType::Ptr(inner_reg) = res_reg else { panic!(); };
                        
                    let (field_offset, field_reg) = fields_offset(*inner_reg, fields_rec.array(), arena, structs, unions)?;
                    let element_size = inner_reg.byte_offset(arena, structs, unions)?;

                    let ptr_offset = get_element_ptr(instructions, stack_size, res_offset, index.map(|x| (x, element_size)), field_offset);
                    let typ = RegisterType::Ptr(arena.alloc(field_reg));
                    return Ok(Some((ptr_offset, typ)));
                },
            };
        },
        Expression::Cast { expr, typ } => {
            let (offset, left_t) = lower_expression(expr, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;

            let cast_type = type_to_register(typ, arena, structs, unions)?;
            let cast_size = cast_type.size();

            if !left_t.is_primitive() || !cast_type.is_primitive() {
                return Err(IRerror::CastType { exp_type: left_t, cast_type });
            }
            stack_push(stack_size, cast_size);

            if left_t == cast_type {
                instructions.push(Instruction::Move { source: offset, destination: *stack_size, size: left_t.size() });
            }
            else if left_t.is_ptr() && cast_type.is_ptr() {
                instructions.push(Instruction::Move { source: offset, destination: *stack_size, size: left_t.size() });
            }
            else if left_t.is_float() && cast_type.is_float() {
                instructions.push(Instruction::ExtendTruncate { 
                    typ: if left_t == RegisterType::F32 { ExtTruncType::Fextend } else { ExtTruncType::Ftruncate }, 
                    source: offset, 
                    from_size: left_t.size(), 
                    destination: *stack_size, 
                    to_size: cast_size 
                });
            }
            else if left_t.is_int() && cast_type.is_int() {
                if left_t.size() == cast_type.size() {
                    instructions.push(Instruction::Move { source: offset, destination: *stack_size, size: left_t.size() });
                }
                else {
                    instructions.push(Instruction::ExtendTruncate { 
                        typ: if left_t.size() as u8 > cast_size as u8 { ExtTruncType::Truncate } else { 
                            if left_t.is_signed() { ExtTruncType::SignExtend } else { ExtTruncType::ZeroExtend } }, 
                        source: offset, 
                        from_size: left_t.size(), 
                        destination: *stack_size, 
                        to_size: cast_size 
                    });
                }
            }
            else if left_t.is_float() && cast_type == RegisterType::Bool {
                instructions.push(Instruction::ImmediateFloat { 
                    long: if left_t.size() == Size::S32 { false } else { true }, 
                    destination: *stack_size, 
                    value: 0.0 
                });
                instructions.push(Instruction::BinaryOperation { 
                    size: left_t.size(), 
                    operation: IRbinaryOperator::FnotEq, 
                    destination: *stack_size, 
                    left: offset, 
                    right: *stack_size 
                }); 
            }
            else if left_t.is_int() && cast_type.is_float() {
                instructions.push(Instruction::Convert { 
                    typ: if left_t.is_signed() { ConvertType::SignedToFloat } else { ConvertType::UnsignedToFloat }, 
                    source: offset, 
                    from_size: left_t.size(), 
                    destination: *stack_size, 
                    to_size: cast_size, 
                });
            }
            else if left_t.is_float() && cast_type.is_int() {
                instructions.push(Instruction::Convert { 
                    typ: if cast_type.is_signed() { ConvertType::FloatToSigned } else { ConvertType::FloatToUnsigned }, 
                    source: offset, 
                    from_size: left_t.size(), 
                    destination: *stack_size, 
                    to_size: cast_size, 
                });
            }
            else {
                return Err(IRerror::CastType { exp_type: left_t, cast_type });
            }
            return Ok(Some((*stack_size, cast_type)));
        },
        Expression::Call { name, parameters } => {
            let register_paratemers = arena.alloc_array(0u32, parameters.len());
            let function = functions.get(*name).ok_or(IRerror::FunctionNotFound { name: arena.alloc_slice(name) })?;
            if function.parameters.len() != parameters.len() { 
                return Err(IRerror::CallParametersCount { expected: function.parameters.len()as u8, found: parameters.len()as u8 });
            }

            for (i, par) in parameters.iter().enumerate() {
                let (offset, expression_type) = lower_expression(par, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;
                register_paratemers[i] = offset;
            
                let this_type = type_to_register(&function.parameters[i].0, arena, structs, unions)?;
                if this_type != expression_type {
                    return Err(IRerror::ParameterType { expected: this_type, found: expression_type });
                }  
            }

            let ret = if let Some(ret_type) = function.return_type.clone() {
                let ret_reg = type_to_register(&ret_type, arena, structs, unions)?;
                if !ret_reg.is_primitive() {
                    panic!();
                }
                stack_push(stack_size, ret_reg.size());
                Some((*stack_size, ret_reg.size(), ret_reg))
            }
            else { None };
            
            instructions.push(Instruction::Call ( 
                arena.alloc((arena.alloc_slice(name) as &[u8], 
                register_paratemers as &[u32],  
                ret.map(|x| (x.0, x.1))
            ))));
            return Ok(ret.map(|x| (x.0, x.2)));
        },
        Expression::Field { expr, field } => {
            let (value_offset, value_reg) = 
                lower_expression(expr, arena, stack_size, instructions, variables, functions, structs, unions)?
                .ok_or(IRerror::EmptyType)?;

            if value_reg.is_ptr() {
                let RegisterType::Ptr(struct_reg) = value_reg else { panic!() };
                let (field_byte_offset, field_reg) = struct_reg.field_offset(arena, structs, unions, field)?; 
                let field_size = field_reg.byte_offset(arena, structs, unions)? as u32;

                stack_push(stack_size, Size::S64);
                instructions.push(Instruction::Immediate { destination: *stack_size, value: field_byte_offset as u64, size: Size::S64 });
                instructions.push(Instruction::BinaryOperation { size: Size::S64, operation: IRbinaryOperator::Add, destination: *stack_size, left: value_offset, right: *stack_size });
                let field_ptr_offset = *stack_size;

                stack_push_struct(stack_size, field_size, field_reg.align(arena, structs, unions)? as u32);
                let dest_offset = *stack_size;
                memcpy_load(instructions, stack_size, field_ptr_offset, dest_offset, field_size);
                return Ok(Some((dest_offset, field_reg)));
            }
            let (field_offset, field_reg) = value_reg.field_offset(arena, structs, unions, field)?;
            let field_size = field_reg.byte_offset(arena, structs, unions)? as u32; 
            stack_push_struct(stack_size, field_size, field_reg.align(arena, structs, unions)? as u32);
            memcpy_stack(instructions, value_offset - field_offset, *stack_size, field_size);
            return Ok(Some((*stack_size, field_reg)));
        },
        Expression::ArrayInit(expressions) => {
            let (exp_offset, array_type) = lower_expression(&expressions[0], arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;
            let element_size = array_type.byte_offset(arena, structs, unions)? as u32;

            stack_push_array(stack_size, element_size, expressions.len() as u32, array_type.align(arena, structs, unions)? as u32);
            let array_start_offset = *stack_size;
            memcpy_stack(instructions, exp_offset, array_start_offset, element_size);
            
            let mut next_element_offset = array_start_offset - element_size;
            for e in expressions[1..].iter() {
                let (exp_offset, exp_type) = lower_expression(e, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;

                if exp_type != array_type {
                    return Err(IRerror::ArrayElementType { expected: array_type, found: exp_type });
                }
                memcpy_stack(instructions, exp_offset, next_element_offset, element_size);
                next_element_offset -= element_size;
            }
            stack_push(stack_size, Size::S64);
            instructions.push(Instruction::AddrOf { source: array_start_offset, destination: *stack_size });

            let ret_type = RegisterType::Ptr(arena.alloc(array_type));
            return Ok(Some((*stack_size, ret_type)));
        },
        Expression::StructInit { name, fields } => {
            let reg = if let Some(s) = structs.get(*name) {
                RegisterType::Struct(arena.alloc_slice(s.name))
            }
            else if let Some(u) = unions.get(*name) {
                if fields.len() > 1 {
                    panic!();
                }
                RegisterType::Union(arena.alloc_slice(u.name))
            }
            else { panic!(); };

            let size = reg.byte_offset(arena, structs, unions)?;
            let align = reg.align(arena, structs, unions)?;
           
            *stack_size = stack_size.next_multiple_of(align as u32);
            *stack_size += size as u32;
            let struct_stack_start = *stack_size;

            for (field_name, field_value) in *fields {
                let (field_offset, field_reg) = reg.field_offset(arena, structs, unions, field_name)?;

                let (value_offset, value_type) = 
                    lower_expression(field_value, arena, stack_size, instructions, variables, functions, structs, unions)?
                    .ok_or(IRerror::EmptyType)?;

                if field_reg != value_type {
                    panic!("FIELD REG: {:?}, VALUE REG: {:?}", field_reg, value_type);
                }
                memcpy_stack(instructions, value_offset, struct_stack_start - field_offset, value_type.byte_offset(arena, structs, unions)? as u32);
            }
            return Ok(Some((struct_stack_start, reg)));
        },
    }
}
fn lower_statement<'b, 'c>(
    statement: &Statement<'b>,
    arena: &'c Arena,
    stack_size: &mut u32, 
    blocks: &mut VecArena<'c, Block<'c>>,
    variables: &mut VecArena<(&'b [u8], u32, RegisterType<'c>)>,
    return_type: Option<RegisterType<'c>>,
    last_loop_start: Option<i32>,
    functions: &HashMap<Box<[u8]>, ASTfunction>,
    breaks: &mut VecArena<(usize, usize)>,
    structs: &HashMap<Box<[u8]>, Struct>,
    unions: &HashMap<Box<[u8]>, Union>,
) -> Result<(), IRerror<'c>> {
    match statement {
        Statement::Assignment { destination, value } => {
            let instructions = &mut blocks.last_mut().expect("blocks have len of atleast 1").instructions;
            let value = lower_expression(value, arena, stack_size, instructions, variables, functions, structs, unions)?;
            
            if let Some(d) = destination {
                let (value_offset, value_type) = value.ok_or(IRerror::EmptyType)?;
                
                if let Expression::UnaryOperator { operator, expr } = d {
                    if *operator != ASTunaryOperator::Dereference {
                        return Err(IRerror::LeftsideOpNotDeref);
                    }
                    let expr_res = lower_expression(&expr, arena, stack_size, instructions, variables, functions, structs, unions)?;
                    let Some((ptr_offset, ptr_reg)) = expr_res else { panic!(); };

                    let RegisterType::Ptr(destination_reg) = ptr_reg else { panic!(); };
                    if *destination_reg != value_type { panic!(); }

                    memcpy_store(instructions, stack_size, ptr_offset, value_offset, destination_reg.byte_offset(arena, structs, unions)?);
                }
                else {
                    let mut expr = d;
                    let mut fields_rec = arena.vec_capacity(4);

                    while let Expression::Field { expr: expr_inner, field: field_inner } = expr {
                        fields_rec.push(*field_inner);
                        expr = expr_inner;
                    }

                    if let Expression::Name(n) = expr {
                        let (_, n_offset, n_reg) = variables.array().iter().find(|x| x.0 == *n).unwrap();
                        if !n_reg.is_ptr() || fields_rec.len() == 0 {
                            let (field_offset, field_reg) = fields_offset(*n_reg, fields_rec.array(), arena, structs, unions)?;
                            if field_reg != value_type { panic!("FIELD: {:?}, VALUE REG: {:?}", field_reg, value_type); }
                            memcpy_stack(instructions, value_offset, *n_offset + field_offset as u32, value_type.byte_offset(arena, structs, unions)? as u32);
                            return Ok(());
                        }
                    }

                    let index = if let Expression::BinaryOperator { operator, left, right } = expr {
                        if *operator != ASTbinaryOperator::Index { panic!(); }
                        let index = lower_expression(*right, arena, stack_size, instructions, variables, functions, structs, unions)?;
                        let Some((index_offset, index_reg)) = index else { panic!() };
                        
                        if !index_reg.is_int() || index_reg.size() != Size::S64 { panic!(); }
                        expr = left;
                        Some(index_offset)
                    } else { None };
                    
                    let res = lower_expression(expr, arena, stack_size, instructions, variables, functions, structs, unions)?;
                    let Some((res_offset, res_reg)) = res else { return Err(IRerror::EmptyType) };
                    let RegisterType::Ptr(inner_reg) = res_reg else { panic!(); };
                        
                    let (field_offset, field_reg) = fields_offset(*inner_reg, fields_rec.array(), arena, structs, unions)?;
                    let store_size = field_reg.byte_offset(arena, structs, unions)?;
                    let element_size = inner_reg.byte_offset(arena, structs, unions)?;
                    if field_reg != value_type { panic!("FIELD: {:?}, VALUE REG: {:?}", field_reg, value_type); }

                    let ptr_offset = get_element_ptr(instructions, stack_size, res_offset, index.map(|x | (x, element_size)), field_offset);
                    memcpy_store(instructions, stack_size, ptr_offset, value_offset, store_size);
                }
            }
        },
        Statement::Return { value } => {
            let instructions = &mut blocks.last_mut().expect("blocks have len of atleast 1").instructions;
            let value = match value {
                Some(v) => lower_expression(v, arena, stack_size, instructions, variables, functions, structs, unions)?,
                None => None,
            };
            if value.map(|x| x.1) != return_type {
                return Err(IRerror::ReturnType { expected: return_type, found: value.map(|x| x.1) });
            }
            instructions.push(Instruction::Return { value: value.map(|x| (x.0, x.1.size())) });
        },
        Statement::If { condition, body, else_body } => {
            let instructions = &mut blocks.last_mut().expect("blocks have len of atleast 1").instructions;
            let (c_offset, c_type) = lower_expression(condition, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;

            if c_type != RegisterType::Bool {
                return Err(IRerror::ConditionType { found: c_type });
            }

            stack_push(stack_size, Size::S8);

            instructions.push(Instruction::Immediate { destination: *stack_size, value: 1, size: Size::S8 });
            instructions.push(Instruction::BinaryOperation { 
                size: Size::S8, 
                operation: IRbinaryOperator::Xor, 
                destination: *stack_size, 
                left: *stack_size, 
                right: c_offset, 
            });

            let condition_reg = *stack_size;
            let condition_index = blocks.len()-1;
            blocks.push(Block { instructions: arena.vec_capacity(16) });

            let var_len = variables.len();

            for s in *body {
                lower_statement(s, arena, stack_size, blocks, variables, return_type, last_loop_start, functions, breaks, structs, unions)?;
            }

            while variables.len() > var_len {
                variables.pop();
            }

            let next_index = blocks.len();

            blocks.get_mut(condition_index).expect("saved index").instructions.push(Instruction::Branch { 
                condition: condition_reg, 
                label: next_index as i32, 
            });

            if let Some(e) = else_body {
                let jump_index = blocks.len()-1;
                
                blocks.push(Block { instructions: arena.vec_capacity(16) });

                let var_len = variables.len();

                for s in *e {
                    lower_statement(s, arena, stack_size, blocks, variables, return_type, last_loop_start, functions, breaks, structs, unions)?;
                }

                while variables.len() > var_len {
                    variables.pop();
                }

                let next_index = blocks.len();

                blocks.get_mut(jump_index).expect("saved index").instructions.push(Instruction::Jump {  
                    label: next_index as i32, 
                });
            }

            blocks.push(Block { instructions: arena.vec_capacity(16) });
        },
        Statement::While { condition, body } => {
            blocks.push(Block { instructions: arena.vec_capacity(16) });
            let condition_block_index = blocks.len()-1;

            let instructions = &mut blocks.last_mut().expect("blocks have len of atleast 1").instructions;
            let (c_offset, c_type) = lower_expression(condition, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;

            if c_type != RegisterType::Bool {
                return Err(IRerror::ConditionType { found: c_type });
            }

            stack_push(stack_size, Size::S8);

            instructions.push(Instruction::Immediate { destination: *stack_size, value: 1, size: Size::S8 });
            instructions.push(Instruction::BinaryOperation { 
                size: Size::S8, 
                operation: IRbinaryOperator::Xor, 
                destination: *stack_size, 
                left: *stack_size, 
                right: c_offset, 
            });

            let condition_reg = *stack_size;

            blocks.push(Block { instructions: arena.vec_capacity(16) });

            let var_len = variables.len();
            let breaks_len = breaks.len();

            for s in *body {
                lower_statement(s, arena, stack_size, blocks, variables, return_type, Some(condition_block_index as i32), functions, breaks, structs, unions)?;
            }

            while variables.len() > var_len {
                variables.pop();
            }

            blocks.last_mut().expect("there is always atleast 1 block").instructions.push(Instruction::Jump { 
                label: condition_block_index as i32, 
            });

            let next_block_index = blocks.len();

            blocks.get_mut(condition_block_index).expect("saved index").instructions.push(Instruction::Branch { 
                condition: condition_reg, 
                label: next_block_index as i32, 
            });

            for (block_index,instruction_index) in &breaks.array()[breaks_len..] {
                *blocks.get_mut(*block_index).expect("saved index").instructions.get_mut(*instruction_index).expect("saved index") 
                    = Instruction::Jump { label: next_block_index as i32 };
            }

            while breaks.len() > breaks_len {
                breaks.pop();
            }
            
            blocks.push(Block { instructions: arena.vec_capacity(16) });
        },
        Statement::Break => {
            let instructions = &mut blocks.last_mut().expect("blocks have len of atleast 1").instructions;

            instructions.push(Instruction::Jump { label: i32::MIN });
            breaks.push((blocks.len()-1, blocks.last().expect("not empty").instructions.len()-1));
        },
        Statement::Continue => {
            if let Some(i) = last_loop_start {
                blocks.last_mut().expect("blocks have len of atleast 1").instructions.push(Instruction::Jump { label: i });
            }
            else { 
                return Err(IRerror::ContinueOutsideLoop);
            }
        },
        Statement::Declaration { typ, name, value } => {
            let instructions = &mut blocks.last_mut().expect("blocks have len of atleast 1").instructions;
            let reg_t = type_to_register(typ, arena, structs, unions)?;

            if variables.array().iter().rev().find(|x| &x.0 == name).is_some() {
                return Err(IRerror::DuplicateVariableName { name: arena.alloc_slice(name) });
            }

            if let Some(v) = value {
                let (value_offset, value_type) = lower_expression(v, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;
                
                if value_type != reg_t {
                    return Err(IRerror::DeclarationDestinationType { expected: reg_t, found: value_type });
                }
                variables.push((name, value_offset, reg_t));
            }
            else {
                stack_push(stack_size, reg_t.size());
                variables.push((name, *stack_size, reg_t));
            }
        },
        Statement::For { declaration, condition, iteration, body } => {
            let var_len = variables.len();
            let breaks_len = breaks.len();

            if let Some(d) = declaration {
                lower_statement(d, arena, stack_size, blocks, variables, return_type, last_loop_start, functions, breaks, structs, unions)?;
            }
            
            blocks.push(Block { instructions: arena.vec_capacity(16) });
            let condition_block_index = blocks.len()-1;

            let instructions = &mut blocks.last_mut().expect("blocks have len of atleast 1").instructions;
            let condition_reg = if let Some(cond) = condition {
                let (c_offset, c_type) = lower_expression(cond, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;

                if c_type != RegisterType::Bool {
                    return Err(IRerror::ConditionType { found: c_type });
                }

                stack_push(stack_size, Size::S8);

                instructions.push(Instruction::Immediate { destination: *stack_size, value: 1, size: Size::S8 });
                instructions.push(Instruction::BinaryOperation { 
                    size: Size::S8, 
                    operation: IRbinaryOperator::Xor, 
                    destination: *stack_size, 
                    left: *stack_size, 
                    right: c_offset, 
                });

                Some(*stack_size)
            }
            else { None };
            
            blocks.push(Block { instructions: arena.vec_capacity(16) });

            for s in *body {
                lower_statement(s, arena, stack_size, blocks, variables, return_type, Some(condition_block_index as i32), functions, breaks, structs, unions)?;
            }

            if let Some(ite) = iteration {
                lower_statement(ite, arena, stack_size, blocks, variables, return_type, Some(condition_block_index as i32), functions, breaks, structs, unions)?;
            }

            while variables.len() > var_len {
                variables.pop();
            }

            blocks.last_mut().expect("blocks have len of atleast 1").instructions.push(Instruction::Jump { 
                label: condition_block_index as i32, 
            });

            let next_block_index = blocks.len();

            if let Some(cond_reg) = condition_reg {
                blocks.get_mut(condition_block_index).expect("saved index").instructions.push(Instruction::Branch { 
                    condition: cond_reg, 
                    label: next_block_index as i32, 
                });
            }

            for (block_index, instruction_index) in &breaks.array()[breaks_len..] {
                *blocks.get_mut(*block_index).expect("saved index").instructions.get_mut(*instruction_index).expect("saved index") 
                    = Instruction::Jump { label: next_block_index as i32 };
            }

            while breaks.len() > breaks_len {
                breaks.pop();
            }
            
            blocks.push(Block { instructions: arena.vec_capacity(16) });
        },
        Statement::DoWhile { body, condition } => {
            blocks.push(Block { instructions: arena.vec_capacity(16) });
            let start_block_index = blocks.len()-1;

            let var_len = variables.len();
            let breaks_len = breaks.len();

            for s in *body {
                lower_statement(s, arena, stack_size, blocks, variables, return_type, Some(start_block_index as i32), functions, breaks, structs, unions)?;
            }

            while variables.len() > var_len {
                variables.pop();
            }

            let instructions = &mut blocks.last_mut().expect("blocks have len of atleast 1").instructions;
            let (c_offset, c_type) = lower_expression(condition, arena, stack_size, instructions, variables, functions, structs, unions)?.ok_or(IRerror::EmptyType)?;

            if c_type != RegisterType::Bool {
                return Err(IRerror::ConditionType { found: c_type });
            }

            let next_block_index = blocks.len();

            blocks.get_mut(start_block_index).expect("saved index").instructions.push(Instruction::Branch { 
                condition: c_offset, 
                label: next_block_index as i32, 
            });

            for (block_index,instruction_index) in &breaks.array()[breaks_len..] {
                *blocks.get_mut(*block_index).expect("saved index").instructions.get_mut(*instruction_index).expect("saved index") 
                    = Instruction::Jump { label: next_block_index as i32 };
            }

            while breaks.len() > breaks_len {
                breaks.pop();
            }

            blocks.push(Block { instructions: arena.vec_capacity(16) });
        },
        Statement::Switch { value, arms, default } => {
            let instructions = &mut blocks.last_mut().expect("blocks have len of atleast 1").instructions;
            let value = lower_expression(value, arena, stack_size, instructions, variables, functions, structs, unions)?;
            let Some(value) = value else { panic!() };

            if !value.1.is_primitive() { panic!() }

            let jumps_block_index = blocks.len();
            let mut jumps = arena.vec_capacity(8);

            for arm in *arms {
                let condition = lower_expression(&arm.0, arena, stack_size, instructions, variables, functions, structs, unions)?;
                let Some(condition) = condition else { panic!() };

                if condition.1 != value.1 { panic!() }

                stack_push(stack_size, Size::S8);
                instructions.push(Instruction::BinaryOperation { size: value.1.size(), operation: IRbinaryOperator::Eq, destination: *stack_size, left: value.0, right: condition.0 });

                instructions.push(Instruction::Branch { condition: *stack_size, label: i32::MIN });
                jumps.push(instructions.len());
            }
            instructions.push(Instruction::Jump { label: i32::MIN });
            let default_jump = instructions.len();

            let mut labels = arena.vec_capacity(8);

            let breaks_len = breaks.len();
            let var_len = variables.len();

            for arm in *arms {
                blocks.push(Block { instructions: arena.vec_capacity(16) });
                labels.push(blocks.len()-1);
                for s in arm.1 {
                    lower_statement(s, arena, stack_size, blocks, variables, return_type, last_loop_start, functions, breaks, structs, unions)?;
                }
                while variables.len() > var_len {
                    variables.pop();
                }
            }
            let default_label = if let Some(default) = default {
                blocks.push(Block { instructions: arena.vec_capacity(16) });
                for s in *default {
                    lower_statement(s, arena, stack_size, blocks, variables, return_type, last_loop_start, functions, breaks, structs, unions)?;
                }
                while variables.len() > var_len {
                    variables.pop();
                }
                Some(blocks.len())
            } else { None };

            blocks.push(Block { instructions: arena.vec_capacity(16) });
            let last_block = blocks.len()-1;
            
            let jumps_block = blocks.get_mut(jumps_block_index).unwrap();
            for (i, j) in jumps.array().iter().enumerate() {
                *jumps_block.instructions.get_mut(*j).unwrap() = Instruction::Branch { condition: *stack_size, label: labels.array()[i] as i32 };
            }
            *jumps_block.instructions.get_mut(default_jump).unwrap() = Instruction::Jump { label: default_label.unwrap_or(last_block) as i32 };

            for (block_index, instruction_index) in &breaks.array()[breaks_len..] {
                *blocks.get_mut(*block_index).expect("saved index").instructions.get_mut(*instruction_index).expect("saved index") 
                    = Instruction::Jump { label: last_block as i32 };
            }

            while breaks.len() > breaks_len {
                breaks.pop();
            }
        },
    }
    return Ok(());
}
fn type_to_register<'b>(typ: &Type, arena: &'b Arena, structs: &HashMap<Box<[u8]>, Struct>, unions: &HashMap<Box<[u8]>, Union>) -> Result<RegisterType<'b>, IRerror<'b>> {
    match typ {
        Type::Name(name) => {
            if structs.get(*name).is_some() {
                return Ok(RegisterType::Struct(arena.alloc_slice(name)));
            }
            if unions.get(*name).is_some() {
                return Ok(RegisterType::Union(arena.alloc_slice(name)));
            }
            match *name {
                b"i8" => return Ok(RegisterType::I8),
                b"i16" => return Ok(RegisterType::I16),
                b"i32" => return Ok(RegisterType::I32),
                b"i64" => return Ok(RegisterType::I64),
                b"u8" => return Ok(RegisterType::U8),
                b"u16" => return Ok(RegisterType::U16),
                b"u32" => return Ok(RegisterType::U32),
                b"u64" => return Ok(RegisterType::U64),
                b"f32" => return Ok(RegisterType::F32),
                b"f64" => return Ok(RegisterType::F64),
                b"bool" => return Ok(RegisterType::Bool),
                _ => return Err(IRerror::InvalidType { typ: arena.alloc_slice(name) }),
            }
        },
        Type::Pointer(t) => {
            return Ok(RegisterType::Ptr(arena.alloc(type_to_register(t, arena, structs, unions)?)));
        }
    }
}
#[derive(PartialEq, Clone, Debug, Copy)]
pub enum RegisterType<'b> {   
    I8,
    I16,
    I32,
    I64,

    U8,
    U16,
    U32,
    U64,

    F32,
    F64,

    Bool,

    Ptr(&'b RegisterType<'b>),

    Struct(&'b [u8]),
    Union(&'b [u8]),
}
impl<'b> RegisterType<'b> {
    fn size(&self) -> Size {
        match self {
            RegisterType::I8 => Size::S8,
            RegisterType::I16 => Size::S16,
            RegisterType::I32 => Size::S32,
            RegisterType::I64 => Size::S64,
            RegisterType::U8 => Size::S8,
            RegisterType::U16 => Size::S16,
            RegisterType::U32 => Size::S32,
            RegisterType::U64 => Size::S64,
            RegisterType::F32 => Size::S32,
            RegisterType::F64 => Size::S64,
            RegisterType::Bool => Size::S8,
            RegisterType::Ptr(_) => Size::S64,
            RegisterType::Struct(_) => panic!(),
            RegisterType::Union(_) => panic!(),
        }
    }
    fn byte_offset<'d>(&self, arena: &'d Arena, structs: &HashMap<Box<[u8]>, Struct>, unions: &HashMap<Box<[u8]>, Union>) -> Result<u64, IRerror<'d>> {
        if self.is_primitive() {
            return Ok(self.size().to_offset());
        }
        if let RegisterType::Struct(s) = self {
            let st = structs.get(*s).unwrap();

            let mut total_size = 0u64;
            for f in st.fields {
                let reg = type_to_register(&f.0, arena, structs, unions)?;
                let offset = reg.byte_offset(arena, structs, unions)?;
                let align = reg.align(arena, structs, unions)?;

                total_size = total_size.next_multiple_of(align);
                total_size += offset;
            }
            return Ok(total_size.next_multiple_of(self.align(arena, structs, unions)?));
        }   
        if let RegisterType::Union(union_name) = self {
            let un = unions.get(*union_name).unwrap();

            let mut max_size = 0u64;
            for f in un.fields {
                let reg = type_to_register(&f.0, arena, structs, unions)?;
                let offset = reg.byte_offset(arena, structs, unions)?;
                max_size = max_size.max(offset);
            }
            return Ok(max_size.next_multiple_of(self.align(arena, structs, unions)?));
        }   
        panic!();
    }
    fn align<'d>(&self, arena: &'d Arena, structs: &HashMap<Box<[u8]>, Struct>, unions: &HashMap<Box<[u8]>, Union>) -> Result<u64, IRerror<'d>> {
        if self.is_primitive() {
            return Ok(self.size().to_offset());
        }
        if let RegisterType::Struct(s) = self {
            let st = structs.get(*s).unwrap();

            let mut max_align = 1u64;
            for f in st.fields {
                let reg = type_to_register(&f.0, arena, structs, unions)?;
                let align = reg.align(arena, structs, unions)?;
                max_align = max_align.max(align);
            }
            return Ok(max_align);
        }   
        if let RegisterType::Union(u) = self {
            let un = unions.get(*u).unwrap();

            let mut max_align = 1u64;
            for f in un.fields {
                let reg = type_to_register(&f.0, arena, structs, unions)?;
                let align = reg.align(arena, structs, unions)?;
                max_align = max_align.max(align);
            }
            return Ok(max_align);
        }   
        panic!();
    }
    fn field_offset<'d>(&self, arena: &'b Arena, structs: &HashMap<Box<[u8]>, Struct>, unions: &HashMap<Box<[u8]>, Union>, field: &[u8]) -> Result<(u32, RegisterType<'b>), IRerror<'b>> {
        if let RegisterType::Union(union_name) = self {
            let u = unions.get(*union_name).unwrap();
            let f = u.fields.iter().find(|x| x.1 == field).unwrap();
            let reg = type_to_register(&f.0, arena, structs, unions)?;
            return Ok((0, reg));
        }
        if let RegisterType::Struct(struct_name) = self {
            let s = structs.get(*struct_name).unwrap();
            let mut offset = 0u32;
            for (f_type, f_name) in s.fields {
                let f_reg = type_to_register(f_type, arena, structs, unions).unwrap();
                offset = offset.next_multiple_of(f_reg.align(arena, structs, unions)? as u32);

                if *f_name == field {
                    return Ok((offset, type_to_register(f_type, arena, structs, unions)?));
                }
                offset += f_reg.byte_offset(arena, structs, unions)? as u32;
            }
        }
        panic!();
    }
    fn is_int(&self) -> bool {
        self.is_signed() || self.is_unsigned()
    }
    fn is_signed(&self) -> bool {
        match self {
            RegisterType::I8 |
            RegisterType::I16 |
            RegisterType::I32 |
            RegisterType::I64 => true,
            _=> false,
        }
    }
    fn is_unsigned(&self) -> bool {
        match self {
            RegisterType::U8 |
            RegisterType::U16 |
            RegisterType::U32 |
            RegisterType::U64 => true,
            _=> false,
        }
    }
    fn is_float(&self) -> bool {
        match self {
            RegisterType::F32 |
            RegisterType::F64 => true,
            _=> false,
        }
    }
    fn is_primitive(&self) -> bool {
        self.is_int() || self.is_float() || *self == RegisterType::Bool || self.is_ptr()
    }
    fn is_ptr(&self) -> bool {
        matches!(self, RegisterType::Ptr(_))
    }
    pub fn to_string(&self) -> String {
        match self {
            RegisterType::I8 => return "i8".to_string(),
            RegisterType::I16 => return  "i16".to_string(),
            RegisterType::I32 => return  "i32".to_string(),
            RegisterType::I64 => return  "i64".to_string(),
            RegisterType::U8 => return  "u8".to_string(),
            RegisterType::U16 => return  "u16".to_string(),
            RegisterType::U32 => return  "u32".to_string(),
            RegisterType::U64 => return  "u64".to_string(),
            RegisterType::F32 => return  "f32".to_string(),
            RegisterType::F64 => return  "f64".to_string(),
            RegisterType::Bool => return  "bool".to_string(),
            RegisterType::Ptr(t) => "*".to_string() + &t.to_string(),
            RegisterType::Struct(s) => format!("{:?}", String::from_utf8_lossy(s)),
            RegisterType::Union(u) => format!("{:?}", String::from_utf8_lossy(u)),
        }
    }
}
fn stack_push(stack_size: &mut u32, size: Size) {
    *stack_size += size.to_offset() as u32;
    *stack_size = stack_size.next_multiple_of(size.to_offset() as u32);
}
fn stack_push_array(stack_size: &mut u32, size: u32, len: u32, align: u32) {
    *stack_size += size * len;
    *stack_size = stack_size.next_multiple_of(align);
}
fn stack_push_struct(stack_size: &mut u32, size: u32, align: u32) {
    *stack_size += size;
    *stack_size = stack_size.next_multiple_of(align);
}
fn memcpy_stack(instructions: &mut VecArena<Instruction>, source: u32, destination: u32, size: u32) {
    let mut remain = size;
    while remain >= 8 {
        instructions.push(Instruction::Move { source: source -(size - remain), destination: destination -(size - remain), size: Size::S64 });
        remain -= 8;
    }
    while remain >= 4 {
        instructions.push(Instruction::Move { source: source -(size - remain), destination: destination -(size - remain), size: Size::S32 });
        remain -= 4;
    }
    while remain >= 2 {
        instructions.push(Instruction::Move { source: source -(size - remain), destination: destination -(size - remain), size: Size::S16 });
        remain -= 2;
    }
    while remain >= 1 {
        instructions.push(Instruction::Move { source: source -(size - remain), destination: destination -(size - remain), size: Size::S8 });
        remain -= 1;
    }
}
fn memcpy_load(instructions: &mut VecArena<Instruction>, stack_size: &mut u32, address: u32, destination: u32, size: u32) {
    if [1,2,4,8].contains(&size) {
        match size {
            1 => instructions.push(Instruction::Load { size: Size::S8, destination, address }),
            2 => instructions.push(Instruction::Load { size: Size::S16, destination, address }),
            4 => instructions.push(Instruction::Load { size: Size::S32, destination, address }),
            8 => instructions.push(Instruction::Load { size: Size::S64, destination, address }),
            _ => {},
        }
        return;
    }
    let mut remain = size;
    stack_push(stack_size, Size::S64);
    instructions.push(Instruction::Move { source: address, destination: *stack_size, size: Size::S64 });
    let ptr_offset = *stack_size;
    stack_push(stack_size, Size::S64);
    let element_size_offset = *stack_size;
    
    fn load_chunk(instructions: &mut VecArena<Instruction>, size: Size, remain: &mut u32, element_size_offset: u32, destination: u32, ptr_offset: u32) {
        if *remain >= size.to_offset() as u32 {
            instructions.push(Instruction::Immediate { destination: element_size_offset, value: size.to_offset(), size: Size::S64 });
        }
        while *remain >= size.to_offset() as u32 {
            instructions.push(Instruction::Load { size: size, destination: destination -(size.to_offset() as u32 - *remain), address: ptr_offset });
            instructions.push(Instruction::BinaryOperation { size: Size::S64, operation: IRbinaryOperator::Add, destination: ptr_offset, left: ptr_offset, right: element_size_offset });
            *remain -= size.to_offset() as u32;
        }
    }
    load_chunk(instructions, Size::S64, &mut remain, element_size_offset, destination, ptr_offset);
    load_chunk(instructions, Size::S32, &mut remain, element_size_offset, destination, ptr_offset);
    load_chunk(instructions, Size::S16, &mut remain, element_size_offset, destination, ptr_offset);
    load_chunk(instructions, Size::S8, &mut remain, element_size_offset, destination, ptr_offset);
}
fn memcpy_store(instructions: &mut VecArena<Instruction>, stack_size: &mut u32, address: u32, source: u32, size: u64) {
    if [1,2,4,8].contains(&size) {
        match size {
            1 => instructions.push(Instruction::Store { size: Size::S8, source, address }),
            2 => instructions.push(Instruction::Store { size: Size::S16, source, address }),
            4 => instructions.push(Instruction::Store { size: Size::S32, source, address }),
            8 => instructions.push(Instruction::Store { size: Size::S64, source, address }),
            _ => {},
        }
        return;
    }
    let mut remain = size as u32;
    stack_push(stack_size, Size::S64);
    instructions.push(Instruction::Move { source: address, destination: *stack_size, size: Size::S64 });
    let ptr_offset = *stack_size;
    stack_push(stack_size, Size::S64);
    let element_size_offset = *stack_size;
    
    fn store_chunk(instructions: &mut VecArena<Instruction>, size: Size, remain: &mut u32, element_size_offset: u32, ptr_offset: u32, source: u32) {
        if *remain >= size.to_offset() as u32 {
            instructions.push(Instruction::Immediate { destination: element_size_offset, value: size.to_offset(), size: Size::S64 });
        }
        while *remain >= size.to_offset() as u32 {
            instructions.push(Instruction::Store { size: size, source: source -(size.to_offset() as u32 - *remain), address: ptr_offset });
            instructions.push(Instruction::BinaryOperation { size: Size::S64, operation: IRbinaryOperator::Add, destination: ptr_offset, left: ptr_offset, right: element_size_offset });
            *remain -= size.to_offset() as u32;
        }
    }
    store_chunk(instructions, Size::S64, &mut remain, element_size_offset, ptr_offset, source);
    store_chunk(instructions, Size::S32, &mut remain, element_size_offset, ptr_offset, source);
    store_chunk(instructions, Size::S16, &mut remain, element_size_offset, ptr_offset, source);
    store_chunk(instructions, Size::S8, &mut remain, element_size_offset, ptr_offset, source);
}
fn fields_offset<'b>(
    reg: RegisterType<'b>, 
    fields: &[&[u8]], 
    arena: &'b Arena, 
    structs: &HashMap<Box<[u8]>, Struct>, 
    unions: &HashMap<Box<[u8]>, Union>
) -> Result<(u64, RegisterType<'b>), IRerror<'b>> {
    let mut field_offset = 0;
    let mut field_reg = reg;
    for f in fields.iter().rev() {
        let a = field_reg.field_offset(arena, structs, unions, f)?;
        field_offset += a.0 as u64;
        field_reg = a.1;
    }
    return Ok((field_offset, field_reg));
}
fn get_element_ptr<'b>(
    instructions: &mut VecArena<Instruction>,
    stack_size: &mut u32,
    mut ptr_offset: u32, 
    index: Option<(u32, u64)>, 
    field_offset: u64,
) -> u32 {
    if let Some((index_offset, element_size)) = index {
        stack_push(stack_size, Size::S64);
        instructions.push(Instruction::Immediate { destination: *stack_size, value: element_size, size: Size::S64 });
        instructions.push(Instruction::BinaryOperation { size: Size::S64, operation: IRbinaryOperator::Mul, destination: *stack_size, left: *stack_size, right: index_offset });
        instructions.push(Instruction::BinaryOperation { size: Size::S64, operation: IRbinaryOperator::Add, destination: *stack_size, left: ptr_offset, right: *stack_size });
        ptr_offset = *stack_size;
    }
    if field_offset != 0 {
        stack_push(stack_size, Size::S64);
        instructions.push(Instruction::Immediate { destination: *stack_size, value: field_offset, size: Size::S64 });
        instructions.push(Instruction::BinaryOperation { size: Size::S64, operation: IRbinaryOperator::Add, destination: *stack_size, left: ptr_offset, right: *stack_size });
        ptr_offset = *stack_size;
    } 
    return ptr_offset;
}