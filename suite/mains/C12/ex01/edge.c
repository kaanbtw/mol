#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_list_push_front(t_list **begin, void *data);
int main(void){
    t_list *h = 0;
    ft_list_push_front(&h, "c");
    ft_list_push_front(&h, "b");
    ft_list_push_front(&h, "a");
    printf("%s %s %s %d\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data, h->next->next->next == 0);
    fr(h);
    h = mk("tail", 0);
    ft_list_push_front(&h, "head");
    printf("%s %s %d\n", (char *)h->data, (char *)h->next->data, h->next->next == 0);
    fr(h);
    return 0;
}
