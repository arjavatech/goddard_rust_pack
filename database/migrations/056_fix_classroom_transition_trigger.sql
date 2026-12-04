-- Migration 056: Fix classroom transition trigger for direct corrections and UTC timezone bug
--
-- Problem 1: update_enrollment_classroom_direct sets SET LOCAL app.skip_transition = 'true'
--   before updating enrollments.classroom_id (for Edit Child Info corrections that should not
--   create a class_transitions history record). The trigger must respect this flag.
--
-- Problem 2: set_school_local_transition_time stored school wall-clock time in transitioned_at,
--   but the check constraint (transitioned_at <= NOW()) compares against UTC. Schools in UTC+
--   timezones (e.g. India IST = UTC+5:30) would always fail this constraint on any classroom
--   transfer. Fixed by storing NOW() (UTC) instead.

-- Fix 1: Add app.skip_transition session-variable check to the classroom transition trigger.
CREATE OR REPLACE FUNCTION track_classroom_transition()
RETURNS TRIGGER AS $$
DECLARE
    current_user_id UUID;
    recent_transition_count INTEGER;
    skip_flag TEXT;
BEGIN
    IF OLD.classroom_id IS DISTINCT FROM NEW.classroom_id THEN

        -- Skip transition tracking for direct corrections (e.g. Edit Child Info).
        -- Caller sets SET LOCAL app.skip_transition = 'true' inside a transaction.
        BEGIN
            skip_flag := current_setting('app.skip_transition', true);
        EXCEPTION WHEN OTHERS THEN
            skip_flag := NULL;
        END;
        IF skip_flag = 'true' THEN
            RETURN NEW;
        END IF;

        -- Deduplicate: skip if the same transition was just recorded (edit sync scenario)
        SELECT COUNT(*) INTO recent_transition_count
        FROM class_transitions
        WHERE enrollment_id = NEW.id
          AND from_classroom_id = OLD.classroom_id
          AND to_classroom_id = NEW.classroom_id
          AND created_at > NOW() - INTERVAL '2 seconds';

        IF recent_transition_count > 0 THEN
            RETURN NEW;
        END IF;

        BEGIN
            current_user_id := current_setting('app.current_user_id', true)::UUID;
        EXCEPTION WHEN OTHERS THEN
            current_user_id := NULL;
        END;

        INSERT INTO class_transitions (
            enrollment_id,
            child_id,
            school_id,
            from_classroom_id,
            to_classroom_id,
            changed_by,
            transitioned_at
        ) VALUES (
            NEW.id,
            NEW.child_id,
            NEW.school_id,
            OLD.classroom_id,
            NEW.classroom_id,
            current_user_id,
            NOW()
        );

    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Fix 2: Store UTC timestamps in class_transitions so check_valid_transition_time
--   (transitioned_at <= NOW()) passes for schools in any timezone.
CREATE OR REPLACE FUNCTION set_school_local_transition_time()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    NEW.created_at := NOW();
    NEW.transitioned_at := NOW();
    RETURN NEW;
END;
$$;
