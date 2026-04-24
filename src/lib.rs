use anchor_lang::prelude::*;

// ID del Solana Program, recuerda actualizarlo al hacer tu propio "build"
declare_id!("CHdrUVz989rqbq4E18Yu4XnVgz7P1N9p1os5Pw11J4HM");

#[program]
pub mod control_escolar {
    use super::*;

    //////////////////////////// Instruccion: Crear Sistema Escolar /////////////////////////////////////
    /*
    Crea la PDA principal que alojará nuestro sistema.
    Aquí se inicializará el vector donde podremos guardar a todos los alumnos registrados.
    
    Parametros de entrada:
        * nombre_institucion -> nombre de la escuela/universidad -> tipo string
     */
    pub fn inicializar_sistema(
        context: Context<NuevoSistema>,
        nombre_institucion: String,
    ) -> Result<()> {
        let owner_id = context.accounts.owner.key();
        msg!("Administrador del sistema: {}", owner_id);

        let alumnos: Vec<Alumno> = Vec::new(); // Crea el vector vacío para los alumnos

        // Guardamos el struct en la cuenta
        context.accounts.sistema.set_inner(SistemaEscolar {
            owner: owner_id,
            nombre_institucion,
            alumnos,
        });
        Ok(())
    }

    //////////////////////////// Instruccion: Registrar Alumno /////////////////////////////////////
    /*
    Agrega un nuevo alumno al vector del SistemaEscolar.
    
    Parametros de entrada:
        * nombre -> nombre completo del alumno -> string
        * carrera -> ingeniería, licenciatura, etc -> string
        * ciclo_escolar -> periodo actual (ej. "2026-A", "8vo Semestre") -> string
     */
    pub fn registrar_alumno(
        context: Context<GestionAlumno>,
        nombre: String,
        carrera: String,
        ciclo_escolar: String,
    ) -> Result<()> {
        require!(
            // Solo el administrador puede registrar alumnos
            context.accounts.sistema.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let alumno = Alumno {
            nombre,
            carrera,
            ciclo_escolar,
        };

        context.accounts.sistema.alumnos.push(alumno); // Se inserta en el vector
        msg!("Alumno registrado exitosamente.");

        Ok(())
    }

    //////////////////////////// Instruccion: Modificar Ciclo Escolar /////////////////////////////////////
    /*
    Busca a un alumno por su nombre y actualiza su ciclo escolar.
    
    Parametros de entrada:
        * nombre -> Nombre del alumno a buscar -> string
        * nuevo_ciclo -> El nuevo ciclo a asignar -> string
     */
    pub fn modificar_ciclo(
        context: Context<GestionAlumno>,
        nombre: String,
        nuevo_ciclo: String,
    ) -> Result<()> {
        require!(
            context.accounts.sistema.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let alumnos = &mut context.accounts.sistema.alumnos;

        for i in 0..alumnos.len() {
            if alumnos[i].nombre == nombre {
                alumnos[i].ciclo_escolar = nuevo_ciclo.clone(); // Se actualiza el string
                msg!(
                    "El ciclo escolar de {} ha sido actualizado a: {}",
                    nombre,
                    nuevo_ciclo
                );
                return Ok(());
            }
        }

        Err(Errores::AlumnoNoExiste.into()) // Si termina el ciclo y no lo encuentra
    }

    //////////////////////////// Instruccion: Ver Alumnos /////////////////////////////////////
    /*
    Muestra en el log toda la información del vector de alumnos.
     */
    pub fn ver_alumnos(context: Context<GestionAlumno>) -> Result<()> {
        require!(
            context.accounts.sistema.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        msg!(
            "Base de datos de alumnos actual: {:#?}",
            context.accounts.sistema.alumnos
        );
        Ok(())
    }

    //////////////////////////// Instruccion: Eliminar Alumno /////////////////////////////////////
    /*
    Busca y elimina a un alumno basándose en su nombre.
    
    Parametros de entrada:
        * nombre -> Nombre del alumno a dar de baja -> string
     */
    pub fn eliminar_alumno(context: Context<GestionAlumno>, nombre: String) -> Result<()> {
        require!(
            context.accounts.sistema.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let alumnos = &mut context.accounts.sistema.alumnos;

        for i in 0..alumnos.len() {
            if alumnos[i].nombre == nombre {
                alumnos.remove(i);
                msg!("El alumno {} ha sido dado de baja del sistema.", nombre);
                return Ok(());
            }
        }
        Err(Errores::AlumnoNoExiste.into())
    }
}

// Códigos de Error
#[error_code]
pub enum Errores {
    #[msg("Acceso denegado. No eres el administrador de este sistema escolar.")]
    NoEresElOwner,
    #[msg("Error, el alumno solicitado no se encuentra en los registros.")]
    AlumnoNoExiste,
}

#[account]
#[derive(InitSpace)]
pub struct SistemaEscolar {
    owner: Pubkey,

    #[max_len(80)]
    nombre_institucion: String,

    #[max_len(50)] // Límite de 50 alumnos en el vector para calcular el INIT_SPACE
    alumnos: Vec<Alumno>,
}

// Struct secundario para dar forma a los datos del estudiante
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub struct Alumno {
    #[max_len(60)]
    nombre: String,

    #[max_len(50)]
    carrera: String,

    #[max_len(20)]
    ciclo_escolar: String,
}

// Contexto para inicializar el sistema
#[derive(Accounts)]
pub struct NuevoSistema<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init, 
        payer = owner, 
        space = SistemaEscolar::INIT_SPACE + 8, // Discriminador de 8 bytes de Anchor
        seeds = [b"sistema_escolar", owner.key().as_ref()], // Semilla de la PDA
        bump 
    )]
    pub sistema: Account<'info, SistemaEscolar>,

    pub system_program: Program<'info, System>,
}

// Contexto genérico para el CRUD de los alumnos
#[derive(Accounts)]
pub struct GestionAlumno<'info> {
    pub owner: Signer<'info>,

    #[account(mut)]
    pub sistema: Account<'info, SistemaEscolar>,
}
