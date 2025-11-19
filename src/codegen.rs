// codegen.rs - Version 100% corrigée pour inkwell 0.4

use crate::ast::*;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::types::{BasicType, BasicTypeEnum};
use inkwell::values::{BasicValueEnum, FunctionValue, PointerValue};
use inkwell::{AddressSpace, IntPredicate, FloatPredicate, OptimizationLevel};
use inkwell::passes::PassManager;
use inkwell::targets::{
    CodeModel, FileType, InitializationConfig, RelocMode, Target, TargetTriple,
};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::path::Path;

/// Erreur de génération de code
#[derive(Debug, Clone)]
pub struct CodeGenError {
    pub message: String,
}

impl fmt::Display for CodeGenError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "CodeGen error: {}", self.message)
    }
}

impl Error for CodeGenError {}

/// Contexte de génération de code
pub struct CodeGenerator<'ctx> {
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>,
    fpm: PassManager<FunctionValue<'ctx>>,
    
    // Tables de symboles - MODIFIÉ pour stocker le type aussi
    variables: HashMap<String, (PointerValue<'ctx>, BasicTypeEnum<'ctx>)>,
    functions: HashMap<String, FunctionValue<'ctx>>,
    structs: HashMap<String, inkwell::types::StructType<'ctx>>,
    
    // Fonction courante
    current_function: Option<FunctionValue<'ctx>>,
}

impl<'ctx> CodeGenerator<'ctx> {
    pub fn new(context: &'ctx Context, module_name: &str) -> Self {
        let module = context.create_module(module_name);
        let builder = context.create_builder();
        
        let fpm = PassManager::create(&module);
        
        fpm.add_instruction_combining_pass();
        fpm.add_reassociate_pass();
        fpm.add_gvn_pass();
        fpm.add_cfg_simplification_pass();
        fpm.add_basic_alias_analysis_pass();
        fpm.add_promote_memory_to_register_pass();
        
        fpm.initialize();

        CodeGenerator {
            context,
            module,
            builder,
            fpm,
            variables: HashMap::new(),
            functions: HashMap::new(),
            structs: HashMap::new(),
            current_function: None,
        }
    }

    pub fn generate(&mut self, program: &Program) -> Result<(), CodeGenError> {
        // Vérifier si le programme a #![no_main]
        let has_no_main = program.attributes.iter().any(|attr| {
            matches!(attr, ProgramAttribute::NoMain)
        });

        for item in &program.items {
            if let Item::Struct(s) = item {
                self.declare_struct(s)?;
            }
        }

        for item in &program.items {
            if let Item::Function(f) = item {
                self.declare_function(f)?;
            }
        }

        for item in &program.items {
            match item {
                Item::Function(f) => self.generate_function(f)?,
                Item::Constant(c) => self.generate_constant(c)?,
                Item::Implementation(impl_) => self.generate_implementation(impl_)?,
                _ => {}
            }
        }

        // Vérifier qu'un point d'entrée existe si nécessaire
        if !has_no_main && !self.has_entry_point(program) {
            return Err(CodeGenError {
                message: "Program must have a 'main' function or @entry_point attribute, or use #![no_main]".to_string(),
            });
        }

        Ok(())
    }

    fn declare_struct(&mut self, struct_def: &Struct) -> Result<(), CodeGenError> {
        let mut field_types = Vec::new();

        for field in &struct_def.fields {
            let field_type = self.ast_type_to_llvm_type(&field.type_)?;
            field_types.push(field_type);
        }

        let struct_type = self.context.opaque_struct_type(&struct_def.name);
        struct_type.set_body(&field_types, false);

        self.structs.insert(struct_def.name.clone(), struct_type);

        Ok(())
    }

    fn declare_function(&mut self, func: &Function) -> Result<(), CodeGenError> {
        let mut param_types = Vec::new();

        for param in &func.parameters {
            let param_type = self.ast_type_to_llvm_type(&param.type_)?;
            param_types.push(param_type.into());
        }

        let fn_type = if let Some(ret_type) = &func.return_type {
            let return_type = self.ast_type_to_llvm_type(ret_type)?;
            return_type.fn_type(&param_types, false)
        } else {
            self.context.void_type().fn_type(&param_types, false)
        };

        // Déterminer le nom exporté de la fonction
        let export_name = self.get_export_name(func);
        
        let function = self.module.add_function(&export_name, fn_type, None);

        // Si c'est un point d'entrée, ajouter le linkage externe
        if self.is_entry_point(func) {
            function.set_linkage(inkwell::module::Linkage::External);
        }

        self.functions.insert(func.name.clone(), function);

        Ok(())
    }

    /// Vérifier si une fonction est un point d'entrée
    fn is_entry_point(&self, func: &Function) -> bool {
        // 1. Fonction nommée "main"
        if func.name == "main" {
            return true;
        }
        
        // 2. Fonction avec attribut @entry_point
        for attr in &func.attributes {
            if attr.name == "entry_point" {
                return true;
            }
        }
        
        false
    }

    /// Obtenir le nom exporté d'une fonction
    fn get_export_name(&self, func: &Function) -> String {
        // Si la fonction a @no_mangle, garder le nom original
        for attr in &func.attributes {
            if attr.name == "no_mangle" {
                return func.name.clone();
            }
        }
        
        // Si c'est un entry_point autre que "main", le renommer en "main"
        if self.is_entry_point(func) && func.name != "main" {
            return "main".to_string();
        }
        
        func.name.clone()
    }

    /// Vérifier si le programme a un point d'entrée
    fn has_entry_point(&self, program: &Program) -> bool {
        for item in &program.items {
            if let Item::Function(func) = item {
                if self.is_entry_point(func) {
                    return true;
                }
            }
        }
        false
    }

    fn generate_function(&mut self, func: &Function) -> Result<(), CodeGenError> {
        let function = *self.functions.get(&func.name)
            .ok_or_else(|| CodeGenError {
                message: format!("Function {} not declared", func.name),
            })?;

        self.current_function = Some(function);

        let entry = self.context.append_basic_block(function, "entry");
        self.builder.position_at_end(entry);

        self.variables.clear();

        // CORRIGÉ : Stocker le type avec le pointeur
        for (i, param) in func.parameters.iter().enumerate() {
            let param_value = function.get_nth_param(i as u32).unwrap();
            let param_type = self.ast_type_to_llvm_type(&param.type_)?;
            let alloca = self.create_entry_block_alloca(&param.name, param_type);
            self.builder.build_store(alloca, param_value).unwrap();
            self.variables.insert(param.name.clone(), (alloca, param_type));
        }

        self.generate_block(&func.body)?;

        let last_block = function.get_last_basic_block().unwrap();
        if last_block.get_terminator().is_none() {
            if func.return_type.is_none() {
                self.builder.build_return(None).unwrap();
            }
        }

        if function.verify(true) {
            self.fpm.run_on(&function);
            Ok(())
        } else {
            Err(CodeGenError {
                message: format!("Invalid function generated: {}", func.name),
            })
        }
    }

    fn generate_implementation(&mut self, impl_: &Implementation) -> Result<(), CodeGenError> {
        for func in &impl_.items {
            self.generate_function(func)?;
        }
        Ok(())
    }

    fn generate_constant(&mut self, constant: &Constant) -> Result<(), CodeGenError> {
        let const_type = self.ast_type_to_llvm_type(&constant.type_)?;
        let const_value = self.generate_expression(&constant.value)?;

        let global = self.module.add_global(const_type, Some(AddressSpace::default()), &constant.name);
        global.set_initializer(&const_value);
        global.set_constant(true);

        Ok(())
    }

    fn generate_block(&mut self, block: &Block) -> Result<(), CodeGenError> {
        for statement in &block.statements {
            self.generate_statement(statement)?;
        }
        Ok(())
    }

    fn generate_statement(&mut self, statement: &Statement) -> Result<(), CodeGenError> {
        match statement {
            Statement::Let { name, type_, value, .. } => {
                let var_type = if let Some(t) = type_ {
                    self.ast_type_to_llvm_type(t)?
                } else if let Some(val) = value {
                    self.generate_expression(val)?.get_type()
                } else {
                    return Err(CodeGenError {
                        message: "Variable must have type or initializer".to_string(),
                    });
                };

                let alloca = self.create_entry_block_alloca(name, var_type);

                if let Some(val) = value {
                    let init_value = self.generate_expression(val)?;
                    self.builder.build_store(alloca, init_value).unwrap();
                }

                // CORRIGÉ : Stocker le type avec le pointeur
                self.variables.insert(name.clone(), (alloca, var_type));
            }

            Statement::Expression { expr, .. } => {
                self.generate_expression(expr)?;
            }

            Statement::Return { value, .. } => {
                if let Some(val) = value {
                    let ret_value = self.generate_expression(val)?;
                    self.builder.build_return(Some(&ret_value)).unwrap();
                } else {
                    self.builder.build_return(None).unwrap();
                }
            }

            Statement::If { condition, then_block, else_block, .. } => {
                let cond_value = self.generate_expression(condition)?;
                let cond_value = cond_value.into_int_value();

                let function = self.current_function.unwrap();

                let then_bb = self.context.append_basic_block(function, "then");
                let else_bb = self.context.append_basic_block(function, "else");
                let merge_bb = self.context.append_basic_block(function, "ifcont");

                self.builder.build_conditional_branch(cond_value, then_bb, else_bb).unwrap();

                self.builder.position_at_end(then_bb);
                self.generate_block(then_block)?;
                if then_bb.get_terminator().is_none() {
                    self.builder.build_unconditional_branch(merge_bb).unwrap();
                }

                self.builder.position_at_end(else_bb);
                if let Some(else_blk) = else_block {
                    self.generate_block(else_blk)?;
                }
                if else_bb.get_terminator().is_none() {
                    self.builder.build_unconditional_branch(merge_bb).unwrap();
                }

                self.builder.position_at_end(merge_bb);
            }

            Statement::For { variable, range, body, .. } |
            Statement::ParallelFor { variable, range, body, .. } => {
                let function = self.current_function.unwrap();

                let (start_expr, end_expr) = if let Expression::Range { start, end, .. } = range {
                    (start.as_ref(), end.as_ref())
                } else {
                    return Err(CodeGenError {
                        message: "For loop requires a range expression".to_string(),
                    });
                };

                let start_value = self.generate_expression(start_expr)?;
                let end_value = self.generate_expression(end_expr)?;
                let loop_type = start_value.get_type();

                let loop_var = self.create_entry_block_alloca(variable, loop_type);
                self.builder.build_store(loop_var, start_value).unwrap();
                
                // CORRIGÉ : Stocker le type avec le pointeur
                self.variables.insert(variable.clone(), (loop_var, loop_type));

                let loop_bb = self.context.append_basic_block(function, "loop");
                let body_bb = self.context.append_basic_block(function, "loop_body");
                let after_bb = self.context.append_basic_block(function, "after_loop");

                self.builder.build_unconditional_branch(loop_bb).unwrap();

                // CORRIGÉ : Utiliser le type stocké directement
                self.builder.position_at_end(loop_bb);
                let current = self.builder.build_load(
                    loop_type.into_int_type(),
                    loop_var,
                    ""
                ).unwrap();
                let condition = self.builder.build_int_compare(
                    IntPredicate::SLT,
                    current.into_int_value(),
                    end_value.into_int_value(),
                    "loopcond",
                ).unwrap();
                self.builder.build_conditional_branch(condition, body_bb, after_bb).unwrap();

                self.builder.position_at_end(body_bb);
                self.generate_block(body)?;

                // CORRIGÉ : Utiliser le type stocké directement
                let current = self.builder.build_load(
                    loop_type.into_int_type(),
                    loop_var,
                    ""
                ).unwrap();
                let next = self.builder.build_int_add(
                    current.into_int_value(),
                    current.get_type().into_int_type().const_int(1, false),
                    "nextvar",
                ).unwrap();
                self.builder.build_store(loop_var, next).unwrap();
                self.builder.build_unconditional_branch(loop_bb).unwrap();

                self.builder.position_at_end(after_bb);
            }

            Statement::Loop { body, .. } => {
                let function = self.current_function.unwrap();

                let loop_bb = self.context.append_basic_block(function, "loop");

                self.builder.build_unconditional_branch(loop_bb).unwrap();
                self.builder.position_at_end(loop_bb);

                self.generate_block(body)?;

                if loop_bb.get_terminator().is_none() {
                    self.builder.build_unconditional_branch(loop_bb).unwrap();
                }
            }

            Statement::Match { arms, .. } => {
                let function = self.current_function.unwrap();
                let merge_bb = self.context.append_basic_block(function, "match_end");

                for (i, arm) in arms.iter().enumerate() {
                    let arm_bb = self.context.append_basic_block(function, &format!("match_arm_{}", i));

                    self.builder.position_at_end(arm_bb);
                    
                    match &arm.body {
                        MatchBody::Expression(e) => {
                            self.generate_expression(e)?;
                        }
                        MatchBody::FunctionCall(name, args) => {
                            let mut arg_values = Vec::new();
                            for arg in args {
                                arg_values.push(self.generate_expression(arg)?.into());
                            }
                            
                            let func = self.functions.get(name)
                                .ok_or_else(|| CodeGenError {
                                    message: format!("Function {} not found", name),
                                })?;
                            
                            self.builder.build_call(*func, &arg_values, "").unwrap();
                        }
                    }

                    if arm_bb.get_terminator().is_none() {
                        self.builder.build_unconditional_branch(merge_bb).unwrap();
                    }
                }

                self.builder.position_at_end(merge_bb);
            }

            Statement::Unsafe { block, .. } => {
                self.generate_block(block)?;
            }

            Statement::Asm { .. } => {
                // L'assembleur inline nécessite une gestion spéciale
            }
        }

        Ok(())
    }

// Dans src/codegen.rs, remplace la fonction generate_expression

fn generate_expression(&mut self, expr: &Expression) -> Result<BasicValueEnum<'ctx>, CodeGenError> {
    match expr {
        Expression::Literal { value, .. } => {
            match value {
                Literal::Integer(n) => {
                    // MODIFIÉ : Générer en i32 par défaut (plus compatible)
                    let int_val = n.parse::<i32>().unwrap_or(0);
                    Ok(self.context.i32_type().const_int(int_val as u64, true).into())
                }
                Literal::Float(f) => {
                    let float_val = f.parse::<f64>().unwrap_or(0.0);
                    Ok(self.context.f64_type().const_float(float_val).into())
                }
                Literal::String(s) => {
                    let string_val = self.builder.build_global_string_ptr(s, "str").unwrap();
                    Ok(string_val.as_pointer_value().into())
                }
                Literal::Bool(b) => {
                    Ok(self.context.bool_type().const_int(*b as u64, false).into())
                }
            }
        }

        Expression::Identifier { name, .. } => {
            let (var_ptr, var_type) = *self.variables.get(name)
                .ok_or_else(|| CodeGenError {
                    message: format!("Variable {} not found", name),
                })?;
            
            let loaded = self.builder.build_load(var_type, var_ptr, name).unwrap();
            Ok(loaded)
        }

        Expression::Binary { left, op, right, .. } => {
            let mut lhs = self.generate_expression(left)?;
            let mut rhs = self.generate_expression(right)?;

            // AJOUTÉ : Convertir les types si nécessaire
            if lhs.is_int_value() && rhs.is_int_value() {
                let lhs_int = lhs.into_int_value();
                let rhs_int = rhs.into_int_value();
                
                // Si les types ne correspondent pas, convertir au type le plus large
                if lhs_int.get_type() != rhs_int.get_type() {
                    let lhs_width = lhs_int.get_type().get_bit_width();
                    let rhs_width = rhs_int.get_type().get_bit_width();
                    
                    if lhs_width < rhs_width {
                        // Étendre lhs au type de rhs
                        lhs = self.builder.build_int_s_extend(
                            lhs_int,
                            rhs_int.get_type(),
                            "sext"
                        ).unwrap().into();
                    } else if rhs_width < lhs_width {
                        // Étendre rhs au type de lhs
                        rhs = self.builder.build_int_s_extend(
                            rhs_int,
                            lhs_int.get_type(),
                            "sext"
                        ).unwrap().into();
                    }
                }
            }

            match op {
                BinaryOp::Add => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_add(
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "addtmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_add(
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "addtmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::Sub => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_sub(
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "subtmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_sub(
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "subtmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::Mul => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_mul(
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "multmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_mul(
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "multmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::Div => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_signed_div(
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "divtmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_div(
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "divtmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::Mod => {
                    Ok(self.builder.build_int_signed_rem(
                        lhs.into_int_value(),
                        rhs.into_int_value(),
                        "modtmp",
                    ).unwrap().into())
                }
                BinaryOp::Eq => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_compare(
                            IntPredicate::EQ,
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "eqtmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_compare(
                            FloatPredicate::OEQ,
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "eqtmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::Ne => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_compare(
                            IntPredicate::NE,
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "netmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_compare(
                            FloatPredicate::ONE,
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "netmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::Lt => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_compare(
                            IntPredicate::SLT,
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "lttmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_compare(
                            FloatPredicate::OLT,
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "lttmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::Le => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_compare(
                            IntPredicate::SLE,
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "letmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_compare(
                            FloatPredicate::OLE,
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "letmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::Gt => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_compare(
                            IntPredicate::SGT,
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "gttmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_compare(
                            FloatPredicate::OGT,
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "gttmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::Ge => {
                    if lhs.is_int_value() {
                        Ok(self.builder.build_int_compare(
                            IntPredicate::SGE,
                            lhs.into_int_value(),
                            rhs.into_int_value(),
                            "getmp",
                        ).unwrap().into())
                    } else {
                        Ok(self.builder.build_float_compare(
                            FloatPredicate::OGE,
                            lhs.into_float_value(),
                            rhs.into_float_value(),
                            "getmp",
                        ).unwrap().into())
                    }
                }
                BinaryOp::And => {
                    Ok(self.builder.build_and(
                        lhs.into_int_value(),
                        rhs.into_int_value(),
                        "andtmp",
                    ).unwrap().into())
                }
                BinaryOp::Or => {
                    Ok(self.builder.build_or(
                        lhs.into_int_value(),
                        rhs.into_int_value(),
                        "ortmp",
                    ).unwrap().into())
                }
            }
        }

        Expression::FunctionCall { name, args, .. } => {
            let function = *self.functions.get(name)
                .ok_or_else(|| CodeGenError {
                    message: format!("Function {} not found", name),
                })?;

            let mut arg_values = Vec::new();
            for arg in args {
                arg_values.push(self.generate_expression(arg)?.into());
            }

            let call = self.builder.build_call(function, &arg_values, "calltmp").unwrap();
            
            if let Some(result) = call.try_as_basic_value().left() {
                Ok(result)
            } else {
                Ok(self.context.i32_type().const_int(0, false).into())
            }
        }

        Expression::Range { start, .. } => {
            self.generate_expression(start)
        }

        _ => {
            Err(CodeGenError {
                message: format!("Expression {:?} not implemented yet", expr),
            })
        }
    }
}

    fn ast_type_to_llvm_type(&self, ast_type: &Type) -> Result<BasicTypeEnum<'ctx>, CodeGenError> {
        match ast_type {
            Type::Primitive(prim, _) => {
                match prim {
                    PrimitiveType::U8 | PrimitiveType::I8 => Ok(self.context.i8_type().into()),
                    PrimitiveType::U16 | PrimitiveType::I16 => Ok(self.context.i16_type().into()),
                    PrimitiveType::U32 | PrimitiveType::I32 => Ok(self.context.i32_type().into()),
                    PrimitiveType::U64 | PrimitiveType::I64 => Ok(self.context.i64_type().into()),
                    PrimitiveType::U128 | PrimitiveType::I128 => Ok(self.context.i128_type().into()),
                    PrimitiveType::USize | PrimitiveType::ISize => Ok(self.context.i64_type().into()),
                    PrimitiveType::F32 => Ok(self.context.f32_type().into()),
                    PrimitiveType::F64 => Ok(self.context.f64_type().into()),
                    PrimitiveType::Str => Ok(self.context.i8_type().ptr_type(AddressSpace::default()).into()),
                    PrimitiveType::Bool => Ok(self.context.bool_type().into()),
                }
            }

            Type::Array { element_type, size, .. } => {
                let elem_type = self.ast_type_to_llvm_type(element_type)?;
                let array_size = match size {
                    ArraySize::Literal(n) => n.parse::<u32>().unwrap_or(0),
                    ArraySize::Const(_) => 0,
                };
                Ok(elem_type.array_type(array_size).into())
            }

            Type::Reference { inner, .. } | Type::Pointer { inner, .. } => {
                let inner_type = self.ast_type_to_llvm_type(inner)?;
                Ok(inner_type.ptr_type(AddressSpace::default()).into())
            }

            Type::Generic { name, .. } => {
                if let Some(struct_type) = self.structs.get(name) {
                    Ok((*struct_type).into())
                } else {
                    Ok(self.context.i64_type().into())
                }
            }

            Type::Unit(_, _) => Ok(self.context.f64_type().into()),
            Type::Void(_) => Ok(self.context.i32_type().into()),

            _ => Ok(self.context.i32_type().into()),
        }
    }

    fn create_entry_block_alloca(&self, name: &str, ty: BasicTypeEnum<'ctx>) -> PointerValue<'ctx> {
        let builder = self.context.create_builder();
        let entry = self.current_function.unwrap().get_first_basic_block().unwrap();

        match entry.get_first_instruction() {
            Some(first_instr) => builder.position_before(&first_instr),
            None => builder.position_at_end(entry),
        }

        builder.build_alloca(ty, name).unwrap()
    }

    pub fn get_module(&self) -> &Module<'ctx> {
        &self.module
    }

    pub fn compile_to_assembly(&self, target_triple: &str, output_path: &Path) -> Result<(), Box<dyn Error>> {
        Target::initialize_all(&InitializationConfig::default());

        let target_triple = TargetTriple::create(target_triple);
        let target = Target::from_triple(&target_triple)
            .map_err(|e| CodeGenError { message: e.to_string() })?;

        let target_machine = target
            .create_target_machine(
                &target_triple,
                "generic",
                "",
                OptimizationLevel::Aggressive,
                RelocMode::Default,
                CodeModel::Default,
            )
            .ok_or_else(|| CodeGenError {
                message: "Failed to create target machine".to_string(),
            })?;

        target_machine
            .write_to_file(&self.module, FileType::Assembly, output_path)
            .map_err(|e| CodeGenError { message: e.to_string() })?;

        Ok(())
    }

    pub fn compile_to_object(&self, target_triple: &str, output_path: &Path) -> Result<(), Box<dyn Error>> {
        Target::initialize_all(&InitializationConfig::default());

        let target_triple = TargetTriple::create(target_triple);
        let target = Target::from_triple(&target_triple)
            .map_err(|e| CodeGenError { message: e.to_string() })?;

        let target_machine = target
            .create_target_machine(
                &target_triple,
                "generic",
                "",
                OptimizationLevel::Aggressive,
                RelocMode::Default,
                CodeModel::Default,
            )
            .ok_or_else(|| CodeGenError {
                message: "Failed to create target machine".to_string(),
            })?;

        target_machine
            .write_to_file(&self.module, FileType::Object, output_path)
            .map_err(|e| CodeGenError { message: e.to_string() })?;

        Ok(())
    }

    pub fn print_ir(&self) -> String {
        self.module.print_to_string().to_string()
    }
}
