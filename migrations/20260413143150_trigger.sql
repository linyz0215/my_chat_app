-- Add migration script here
CREATE OR REPLACE FUNCTION update_chat_change()
    RETURNS TRIGGER 
    AS $$
BEGIN
    RAISE NOTICE 'update chat: %', NEW;
    PERFORM pg_notify('chat_events', json_build_object('op', TG_OP, 'old', OLD, 'new', NEW)::TEXT);
    RETURN NEW;
END;
    $$ 
    LANGUAGE plpgsql;

CREATE TRIGGER update_to_chat_trigger
AFTER INSERT OR UPDATE ON Chat
FOR EACH ROW
EXECUTE FUNCTION update_chat_change();

CREATE OR REPLACE FUNCTION update_message_change()
    RETURNS TRIGGER 
    AS $$
    DECLARE USERS bigint[];
BEGIN
    IF TG_OP = 'INSERT' THEN
        RAISE NOTICE 'insert message: %', NEW;
        SELECT members INTO USERS FROM Chat WHERE id = NEW.chat_id;
        PERFORM 
            pg_notify('message_events', json_build_object('message', NEW, 'users', USERS)::TEXT);
    END IF;
    RETURN NEW;
END;
    $$ 
    LANGUAGE plpgsql;   

CREATE TRIGGER update_to_message_trigger
AFTER INSERT OR UPDATE ON Messages
FOR EACH ROW
EXECUTE FUNCTION update_message_change();
